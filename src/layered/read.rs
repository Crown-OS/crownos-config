use std::io;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::write::refresh_user_file;
use super::{loaded_defaults, migrate, user_file};
use crate::layers::SectionFiles;
use crate::patch::PatchError;
use crate::section_keys::SectionKeys;

/// The section without the user's file, for a reader that must not stop when
/// that file cannot be read.
pub(crate) struct Fallback<T> {
    pub defaults: T,
    pub error: PatchError,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadMode {
    Refresh,
    PreviewEdit,
}

pub(crate) struct Section<T> {
    pub value: T,
    pub defaults: SectionKeys,
}

/// An edit must see the same values as a load, including any migration.
/// Only a load can update files before the caller validates the edit.
pub(crate) fn read_section<T: DeserializeOwned + Serialize + Default>(
    section: &str,
    files: &SectionFiles,
    mode: ReadMode,
) -> Result<Section<T>, Fallback<T>> {
    let default_keys = read_default_layers(files);
    let defaults: T = default_keys.parse_value().unwrap_or_default();
    let canonical_defaults = SectionKeys::of_value(&defaults).unwrap_or_default();
    if mode == ReadMode::Refresh {
        loaded_defaults::remember(section, canonical_defaults.clone());
    }

    let user_text = match std::fs::read_to_string(&files.user) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if mode == ReadMode::Refresh {
                let _ = refresh_user_file(
                    section,
                    files,
                    None,
                    &SectionKeys::default(),
                    &canonical_defaults,
                );
            }
            return Ok(Section {
                value: defaults,
                defaults: canonical_defaults,
            });
        }
        Err(error) => {
            return Err(Fallback {
                defaults,
                error: error.into(),
            });
        }
    };
    let mut user_keys = match SectionKeys::parse(&user_text) {
        Ok(keys) => keys,
        Err(error) => {
            return Err(Fallback {
                defaults,
                error: unparseable(section, &error),
            });
        }
    };
    let keep = migrate::keeps_user_file(files);
    let refresh = |keys: &SectionKeys| {
        refresh_user_file(section, files, Some(&user_text), keys, &canonical_defaults)
    };
    let outdated = (keep
        && mode == ReadMode::Refresh
        && user_file::has_outdated_defaults(&user_text, &canonical_defaults))
    .then(|| user_keys.clone());
    if !keep
        && let Some(reduced) = migrate::reduce_to_user_changes::<T>(
            section,
            files,
            &default_keys,
            &canonical_defaults,
            &user_keys,
        )
        && (mode == ReadMode::PreviewEdit || refresh(&reduced).is_ok())
    {
        user_keys = reduced;
    }
    match default_keys.overlaid(user_keys).parse_value() {
        Ok(value) => {
            if let Some(keys) = outdated {
                let _ = refresh(&keys);
            }
            Ok(Section {
                value,
                defaults: canonical_defaults,
            })
        }
        Err(error) => Err(Fallback {
            defaults,
            error: unparseable(section, &error),
        }),
    }
}

/// The RON text of the default layers with the user's file on top, before any
/// field default applies. `None` when the user's file cannot be read or parsed.
pub fn merged_section_text(section: &str) -> Option<String> {
    merged_text(&SectionFiles::for_section(section))
}

pub(crate) fn merged_text(files: &SectionFiles) -> Option<String> {
    let user_keys = match std::fs::read_to_string(&files.user) {
        Ok(text) => SectionKeys::parse(&text).ok()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => SectionKeys::default(),
        Err(_) => return None,
    };
    Some(read_default_layers(files).overlaid(user_keys).to_ron())
}

/// A layer file that is missing or does not parse adds nothing.
pub(super) fn read_default_layers(files: &SectionFiles) -> SectionKeys {
    files
        .default_layers
        .iter()
        .filter_map(|layer| std::fs::read_to_string(layer).ok())
        .filter_map(|text| SectionKeys::parse(&text).ok())
        .fold(SectionKeys::default(), SectionKeys::overlaid)
}

fn unparseable(section: &str, error: &ron::error::SpannedError) -> PatchError {
    PatchError::Unparseable {
        section: section.to_owned(),
        message: error.to_string(),
    }
}
