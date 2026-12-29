use std::io;

use crate::layers::SectionFiles;

#[cfg(target_os = "linux")]
pub(super) type UpdateGuard = std::fs::File;
#[cfg(not(target_os = "linux"))]
pub(super) type UpdateGuard = std::sync::MutexGuard<'static, ()>;

/// Renames replace the section inode. Its parent stays in place across
/// updates, so writers in different desktop processes can lock the same file.
/// Run custom serializers and deserializers outside the lock. They can
/// access other sections and take the same lock.
#[cfg(target_os = "linux")]
pub(super) fn lock_updates(files: &SectionFiles) -> io::Result<UpdateGuard> {
    let directory = files.user.parent().ok_or(io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(directory)?;
    let guard = std::fs::File::open(directory)?;
    guard.lock()?;
    Ok(guard)
}

#[cfg(not(target_os = "linux"))]
pub(super) fn lock_updates(_: &SectionFiles) -> io::Result<UpdateGuard> {
    static WRITER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    Ok(WRITER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()))
}
