use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The publisher consumes the temporary file on success.
pub(super) fn stage(
    destination: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
    publish: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);
    let (temporary, mut file) = loop {
        let index = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let path = destination.with_added_extension(format!("tmp.{}.{index}", std::process::id()));
        match File::create_new(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let written = write(&mut file);
    drop(file);
    written.and_then(|()| publish(&temporary)).inspect_err(|_| {
        let _ = fs::remove_file(temporary);
    })
}
