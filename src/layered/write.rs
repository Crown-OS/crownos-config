use std::io::{self, Write};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::lock::lock_updates;
use super::read::{Section, read_default_layers};
use super::stage::stage;
use super::{loaded_defaults, migrate, user_file};
use crate::layers::SectionFiles;
use crate::section_keys::SectionKeys;
use crate::util::{hash_bytes, rename_and_record};

/// Writes the keys of `value` that the user changed: the keys that the user's
/// file already has, and the keys whose value differs from the defaults that
/// the last read of the section gave.
pub(crate) fn write_section<T: Serialize + DeserializeOwned + Default>(
    section: &str,
    files: &SectionFiles,
    value: &T,
) -> io::Result<()> {
    let mut user_changes = SectionKeys::of_value(value).map_err(invalid_data)?;
    let defaults =
        loaded_defaults::recall(section).unwrap_or_else(|| current_canonical_defaults::<T>(files));
    let _guard = lock_updates(files)?;
    let existing_user_keys = existing_user_changes::<T>(files, &defaults)?;
    user_changes
        .retain(|key, value| existing_user_keys.contains(key) || defaults.get(key) != Some(value));
    write_user_file(section, files, &user_changes, &defaults)?;
    migrate::mark_reduced(files);
    Ok(())
}

/// Like [`write_section`] for an edit of single keys, such as a theme that
/// sets a key and later sets it back: a key that the edit sets to its default
/// leaves the user's file, so the file is the same as before the theme.
pub(crate) fn write_section_edit<T: Serialize + DeserializeOwned + Default>(
    section: &str,
    files: &SectionFiles,
    original: &Section<T>,
    edited: &T,
) -> io::Result<()> {
    let original_keys = SectionKeys::of_value(&original.value).map_err(invalid_data)?;
    let mut edits = SectionKeys::of_value(edited).map_err(invalid_data)?;
    edits.retain(|key, value| original_keys.get(key) != Some(value));

    // The caller can run other edits while preparing this one. Apply the
    // difference to the latest file after the caller has returned.
    let _guard = lock_updates(files)?;
    let defaults = &original.defaults;
    let mut user_changes = existing_user_changes::<T>(files, defaults)?;
    user_changes.retain(|key, _| !edits.contains(key));
    edits.retain(|key, value| defaults.get(key) != Some(value));
    user_changes.overlay(edits);
    write_user_file(section, files, &user_changes, defaults)?;
    migrate::mark_reduced(files);
    Ok(())
}

/// Removes `keys` from the user's file, so that they follow the defaults again.
/// The comments show the defaults of the last read of the section in this
/// process, or else the default layers; the next read of the section writes
/// the comments of the keys that only the program knows.
pub fn reset_keys(section: &str, keys: &[&str]) -> io::Result<()> {
    let files = SectionFiles::for_section(section);
    if !files.user.try_exists()? {
        return Ok(());
    }
    let _guard = lock_updates(&files)?;
    let text = match std::fs::read_to_string(&files.user) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let mut user_changes = SectionKeys::parse(&text).map_err(invalid_data)?;
    user_changes.retain(|key, _| !keys.contains(&key));
    if !migrate::keeps_user_file(&files) {
        migrate::keep_file_before_layers(&files)?;
    }
    let defaults = loaded_defaults::recall(section).unwrap_or_else(|| read_default_layers(&files));
    write_user_file(section, &files, &user_changes, &defaults)
}

/// Refresh only the version that was read. A newer edit already has its
/// own defaults and must stay in place.
pub(super) fn refresh_user_file(
    section: &str,
    files: &SectionFiles,
    expected: Option<&str>,
    user_changes: &SectionKeys,
    defaults: &SectionKeys,
) -> io::Result<()> {
    let _guard = lock_updates(files)?;
    match std::fs::read_to_string(&files.user) {
        Ok(text) if Some(text.as_str()) == expected => {
            if !migrate::keeps_user_file(files) {
                migrate::keep_file_before_layers(files)?;
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound && expected.is_none() => {}
        Err(error) => return Err(error),
        Ok(_) => return Err(io::Error::other("section changed during refresh")),
    }
    if expected.is_some() || !defaults.is_empty() {
        write_user_file(section, files, user_changes, defaults)?;
    }
    migrate::mark_reduced(files);
    Ok(())
}

fn write_user_file(
    section: &str,
    files: &SectionFiles,
    user_changes: &SectionKeys,
    defaults: &SectionKeys,
) -> io::Result<()> {
    if let Some(directory) = files.user.parent() {
        std::fs::create_dir_all(directory)?;
    }
    let text = user_file::render(section, defaults, user_changes);
    // The file follows schema order, which can differ from the edit order.
    // Compare the same merged text that a watcher will read.
    let written = SectionKeys::parse(&text).map_err(invalid_data)?;
    let merged = read_default_layers(files).overlaid(written);
    let hash = hash_bytes(merged.to_ron().as_bytes());
    stage(
        &files.user,
        |file| file.write_all(text.as_bytes()),
        |temporary| rename_and_record(section, hash, temporary, &files.user),
    )
}

fn existing_user_changes<T: Serialize + DeserializeOwned + Default>(
    files: &SectionFiles,
    canonical_defaults: &SectionKeys,
) -> io::Result<SectionKeys> {
    let text = match std::fs::read_to_string(&files.user) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(SectionKeys::default()),
        Err(error) => return Err(error),
    };
    let user_keys = SectionKeys::parse(&text).map_err(invalid_data)?;
    if migrate::keeps_user_file(files) {
        canonical_defaults
            .clone()
            .overlaid(user_keys.clone())
            .parse_value::<T>()
            .map_err(invalid_data)?;
        return Ok(user_keys);
    }
    let changes = migrate::reduce_to_user_changes::<T>(
        files,
        &read_default_layers(files),
        canonical_defaults,
        &user_keys,
    )
    .ok_or(io::ErrorKind::InvalidData)?;
    migrate::keep_file_before_layers(files)?;
    Ok(changes)
}

fn current_canonical_defaults<T: Serialize + DeserializeOwned + Default>(
    files: &SectionFiles,
) -> SectionKeys {
    let defaults: T = read_default_layers(files).parse_value().unwrap_or_default();
    SectionKeys::of_value(&defaults).unwrap_or_default()
}

fn invalid_data(error: impl std::error::Error + Send + Sync + 'static) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}
