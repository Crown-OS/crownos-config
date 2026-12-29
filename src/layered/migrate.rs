//! Earlier releases copied the distro files into each new home and wrote out
//! every field the first time an app ran. Such a file pins each default for
//! ever. When the release allows it (see [`REDUCTION_FLAG_FILE`]), the first
//! read reduces it to the keys whose value differs from the
//! current defaults and from the defaults of each earlier release. A marker
//! outside the file records the reduction, also for a section that had no
//! file, so a file that the user writes after that keeps every key. The file
//! as it was stays beside it as `<section>.ron.before-layers`: a rollback to a
//! release without layers reads only the user's file, and the user can copy
//! it back.

use std::{fs, io, iter};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{ReadMode, stage::stage, write::write_user_file};
use crate::layers::{REDUCTION_FLAG_FILE, SectionFiles};
use crate::section_keys::SectionKeys;

const BEFORE_LAYERS_EXTENSION: &str = "ron.before-layers";

/// The user's changes after the reduction, or `user_keys` unchanged when the
/// reduction cannot parse the section or cannot write the result.
pub(super) fn reduce_to_user_changes<T: DeserializeOwned + Serialize + Default>(
    section: &str,
    files: &SectionFiles,
    default_keys: &SectionKeys,
    canonical_defaults: &SectionKeys,
    user_keys: SectionKeys,
    mode: ReadMode,
) -> SectionKeys {
    let merged = default_keys.clone().overlaid(user_keys.clone());
    let Some(mut user_changes) = merged
        .parse_value::<T>()
        .ok()
        .and_then(|value| SectionKeys::of_value(&value).ok())
    else {
        return user_keys;
    };
    let shipped_defaults: Vec<SectionKeys> = iter::once(canonical_defaults.clone())
        .chain(earlier_release_defaults::<T>(files))
        .collect();
    user_changes.retain(|key, value| {
        user_keys.contains(key)
            && !shipped_defaults
                .iter()
                .any(|defaults| defaults.get(key) == Some(value))
    });
    if mode == ReadMode::PreviewEdit {
        return user_changes;
    }
    let written = keep_file_before_layers(files)
        .and_then(|()| write_user_file(section, files, &user_changes, canonical_defaults));
    match written {
        Ok(()) => {
            mark_reduced(files);
            user_changes
        }
        Err(_) => user_keys,
    }
}

/// True when the user's file holds only the user's changes, or when this
/// release does not reduce files yet: then the file is used as it is.
pub(super) fn keeps_user_file(files: &SectionFiles) -> bool {
    is_reduced(files) || !reduction_allowed(files)
}

fn is_reduced(files: &SectionFiles) -> bool {
    files.reduced_marker.exists()
}

fn reduction_allowed(files: &SectionFiles) -> bool {
    files.defaults_history.join(REDUCTION_FLAG_FILE).exists()
}

/// A failure only means that the next read tries the reduction again. A
/// release that does not reduce files writes no marker, so the first release
/// that reduces them still does.
pub(super) fn mark_reduced(files: &SectionFiles) {
    if is_reduced(files) || !reduction_allowed(files) {
        return;
    }
    if let Some(directory) = files.reduced_marker.parent() {
        let _ = std::fs::create_dir_all(directory);
    }
    let _ = std::fs::write(&files.reduced_marker, "");
}

pub(super) fn keep_file_before_layers(files: &SectionFiles) -> io::Result<()> {
    let copy = files.user.with_extension(BEFORE_LAYERS_EXTENSION);
    if copy.is_file() {
        return Ok(());
    }
    let mut source = fs::File::open(&files.user)?;
    let metadata = source.metadata()?;
    stage(
        &copy,
        |file| {
            file.set_permissions(metadata.permissions())?;
            if io::copy(&mut source, file)? != metadata.len() {
                return Err(io::Error::other("the section changed during backup"));
            }
            file.sync_all()
        },
        |temporary| {
            if let Err(error) = fs::hard_link(temporary, &copy)
                && (error.kind() != io::ErrorKind::AlreadyExists || !copy.is_file())
            {
                return Err(error);
            }
            fs::remove_file(temporary)
        },
    )
}

fn earlier_release_defaults<T: DeserializeOwned + Serialize + Default>(
    files: &SectionFiles,
) -> impl Iterator<Item = SectionKeys> {
    files
        .earlier_release_defaults()
        .into_iter()
        .filter_map(|file| std::fs::read_to_string(file).ok())
        .filter_map(|text| SectionKeys::parse(&text).ok()?.parse_value::<T>().ok())
        .filter_map(|defaults| SectionKeys::of_value(&defaults).ok())
}
