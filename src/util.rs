use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::{
    hash::{DefaultHasher, Hasher},
    path::{Path, PathBuf},
};

use crate::config_dir;

/// Hash used everywhere in this crate to compare file contents. Not stable
/// across processes; it only answers "are these the same bytes?" within a run.
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    hasher.finish()
}

/// Full path of a section's file: `config_dir()/<section>.ron`.
///
/// `section` is the lowercase menu name - see the `SECTION` constants in
/// [`schema`], e.g. [`schema::Wifi::SECTION`].
pub fn path_for(section: &str) -> PathBuf {
    config_dir().join(format!("{section}.ron"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct WriteStamp {
    hash: u64,
    revision: u64,
}

#[derive(Default)]
struct Writes {
    revision: u64,
    sections: HashMap<String, WriteStamp>,
}

impl Writes {
    fn record(&mut self, section: &str, hash: u64) {
        self.revision = self.revision.wrapping_add(1);
        let stamp = WriteStamp {
            hash,
            revision: self.revision,
        };
        self.sections.insert(section.to_owned(), stamp);
    }
}

fn writes() -> MutexGuard<'static, Writes> {
    static WRITES: LazyLock<Mutex<Writes>> = LazyLock::new(|| Mutex::new(Writes::default()));
    WRITES.lock().unwrap_or_else(|error| error.into_inner())
}

/// Claim `hash` as "written by us". [`save`](crate::save) does this for you;
/// call it directly only if you bypass `save` and write a section yourself.
pub fn record_written(section: &str, hash: u64) {
    writes().record(section, hash);
}

/// Keep the rename and its hash in the same order for concurrent writers.
/// A watcher that sees the rename waits here until the new hash is visible.
pub(crate) fn rename_and_record(
    section: &str,
    hash: u64,
    temporary: &Path,
    destination: &Path,
) -> std::io::Result<()> {
    let mut writes = writes();
    std::fs::rename(temporary, destination)?;
    writes.record(section, hash);
    Ok(())
}

/// Forget the hash [`save`](crate::save) recorded for `section`, so the next
/// write of any bytes counts as an outside change.
pub fn forget_written(section: &str) {
    writes().sections.remove(section);
}

/// Hash of the bytes this process last wrote for `section`. `None` means
/// whatever is on disk came from somewhere else.
pub fn last_written(section: &str) -> Option<u64> {
    writes().sections.get(section).map(|stamp| stamp.hash)
}

pub(crate) struct ObservedWrite {
    pub bytes: Vec<u8>,
    pub hash: u64,
    pub echo: bool,
}

pub(crate) fn observe_write(
    section: &str,
    mut read: impl FnMut() -> Option<String>,
) -> Option<ObservedWrite> {
    loop {
        let before = writes().sections.get(section).copied();
        let bytes = read()?.into_bytes();
        let hash = hash_bytes(&bytes);
        let mut writes = writes();
        let after = writes.sections.get(section).copied();
        let echo = after.is_some_and(|stamp| stamp.hash == hash);
        if !echo {
            // Two saves can restore the original hash while we read the
            // intermediate file. Compare revisions before clearing the stamp.
            if before != after {
                continue;
            }
            writes.sections.remove(section);
        }
        return Some(ObservedWrite { bytes, hash, echo });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_during_a_watcher_read_is_not_an_external_edit() -> std::io::Result<()> {
        let section = "overlapping-writes";
        for latest in ["new", "first"] {
            record_written(section, hash_bytes(b"first"));
            let mut reads = 0;
            let observed = observe_write(section, || {
                reads += 1;
                if reads == 1 {
                    record_written(section, hash_bytes(b"middle"));
                    record_written(section, hash_bytes(latest.as_bytes()));
                    Some("middle".into())
                } else {
                    Some(latest.into())
                }
            })
            .ok_or_else(|| std::io::Error::other("missing update"))?;
            assert!(observed.echo);
            assert_eq!(observed.bytes, latest.as_bytes());
            assert_eq!(last_written(section), Some(observed.hash));

            let external = observe_write(section, || Some("outside".into()))
                .ok_or_else(|| std::io::Error::other("missing outside edit"))?;
            assert!(!external.echo);
            assert_eq!(last_written(section), None);
        }
        Ok(())
    }

    #[test]
    fn a_failed_rename_keeps_the_previous_hash() {
        let section = "failed-rename";
        record_written(section, 123);
        assert!(rename_and_record(section, 456, Path::new(""), Path::new("")).is_err());
        assert_eq!(last_written(section), Some(123));
        forget_written(section);
    }

    #[test]
    fn test_hash_bytes_consistency() {
        let input = b"hello world";

        let hash1 = hash_bytes(input);
        let hash2 = hash_bytes(input);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_hash_bytes_different_inputs() {
        let hash1 = hash_bytes(b"section_a");
        let hash2 = hash_bytes(b"section_b");

        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_hash_bytes_empty() {
        let hash = hash_bytes(b"");
        assert_eq!(hash, hash_bytes(&[]));
    }

    #[test]
    fn test_path_for() {
        let section = "wifi";
        let path = path_for(section);

        // Path should end with "<section>.ron"
        assert_eq!(path.file_name().unwrap(), "wifi.ron");

        // Path should start with `config_dir()`
        assert!(path.starts_with(config_dir()));
    }
}
