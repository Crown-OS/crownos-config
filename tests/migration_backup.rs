#![cfg(target_os = "linux")]

use std::{env, fs, process::Command, time::SystemTime};

use crownos_config::{CONFIG_DIR_ENV, Compositor, PatchError, layers, write_keys};

#[test]
fn interrupted_backup_is_retried_in_full() -> Result<(), Box<dyn std::error::Error>> {
    const CHILD: &str = "CROWNOS_TEST_BACKUP_WRITE";
    if let Some(mode) = env::var_os(CHILD) {
        let result = write_keys(Compositor::SECTION, [("startup", "[\"new\"]")]);
        if mode == "limited" {
            assert!(matches!(result, Err(PatchError::Io(_))));
        } else {
            result?;
        }
        return Ok(());
    }

    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let root = env::temp_dir().join(format!("config-backup-{id}"));
    fs::create_dir(&root)?;
    fs::write(root.join(layers::REDUCTION_FLAG_FILE), "")?;
    let user = root.join("compositor.ron");
    let backup = user.with_extension("ron.before-layers");
    let original = format!("(startup: [\"{}\"])", "x".repeat(16_384));
    fs::write(&user, &original)?;

    for mode in ["limited", "retry"] {
        let mut child = if mode == "limited" {
            // Limit only this writer. The parent must be able to check the
            // original file and run the next write without the size limit.
            let mut shell = Command::new("sh");
            shell.args(["-c", r#"trap '' XFSZ; ulimit -f 4 && exec "$@""#, "sh"]);
            shell.arg(env::current_exe()?);
            shell
        } else {
            Command::new(env::current_exe()?)
        };
        let output = child
            .args(["--exact", "interrupted_backup_is_retried_in_full"])
            .env(CHILD, mode)
            .env(CONFIG_DIR_ENV, &root)
            .env(layers::CONFIG_LAYERS_ENV, "")
            .env(layers::CONFIG_HISTORY_ENV, &root)
            .output()?;
        assert!(output.status.success(), "{mode} writer failed: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        if mode == "limited" {
            assert_eq!(fs::read_to_string(&user)?, original);
            assert!(!backup.exists());
            assert!(!root.join(".layered/compositor").exists());
            assert_eq!(fs::read_dir(&root)?.count(), 2);
        }
    }

    assert_eq!(fs::read_to_string(backup)?, original);
    assert!(fs::read_to_string(user)?.contains("\"new\""));
    fs::remove_dir_all(root)?;
    Ok(())
}
