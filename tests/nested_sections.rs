#![cfg(target_os = "linux")]

use std::{env, error::Error, fs, io, process::Command, time::SystemTime};

use crownos_config::{
    CONFIG_DIR_ENV, Sound, USER_FILE_HEADER, layers, load, path_for, reset_keys, save,
};
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

const OUTER: &str = "outer";
const NESTED: &str = "nested";
const LOADS_NESTED: u32 = 43;
const OVERTAKEN: u32 = 44;
const CHANGING: u32 = 45;
const LAST_CHANGE: u32 = 173;
const NEWER_EDIT: &str = "(height: \"not a number\")";

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Outer {
    #[serde(deserialize_with = "use_other_sections")]
    height: u32,
    width: u32,
}

fn use_other_sections<'de, D: Deserializer<'de>>(input: D) -> Result<u32, D::Error> {
    let height = u32::deserialize(input)?;
    match height {
        LOADS_NESTED => {
            let _: Sound = load(NESTED);
            reset_keys(NESTED, &["muted"]).map_err(D::Error::custom)?;
        }
        OVERTAKEN => fs::write(path_for(OUTER), NEWER_EDIT).map_err(D::Error::custom)?,
        CHANGING..LAST_CHANGE => fs::write(path_for(OUTER), format!("(height: {})", height + 1))
            .map_err(D::Error::custom)?,
        _ => {}
    }
    Ok(height)
}

/// A save that waits for its own lock never ends, so each save runs in a
/// process that `timeout` can stop.
#[test]
fn a_save_runs_the_code_of_the_type_without_the_lock() -> Result<(), Box<dyn Error>> {
    const CHILD: &str = "CROWNOS_TEST_NESTED_SECTION";
    if let Some(case) = env::var_os(CHILD) {
        return match case.to_str() {
            Some("overtaken") => check_overtaken_save(),
            Some("changing") => check_contended_save(),
            case => check_nested_load(case == Some("reduced")),
        };
    }

    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    for case in ["kept", "reduced", "overtaken", "changing"] {
        let root = env::temp_dir().join(format!("config-nested-{case}-{id}"));
        fs::create_dir(&root)?;
        if case == "reduced" {
            fs::write(root.join(layers::REDUCTION_FLAG_FILE), "")?;
        }
        let output = Command::new("timeout")
            .arg("60")
            .arg(env::current_exe()?)
            .args([
                "--exact",
                "a_save_runs_the_code_of_the_type_without_the_lock",
            ])
            .env(CHILD, case)
            .env(CONFIG_DIR_ENV, &root)
            .env(layers::CONFIG_LAYERS_ENV, "")
            .env(layers::CONFIG_HISTORY_ENV, &root)
            .output()?;
        fs::remove_dir_all(root)?;
        assert_ne!(output.status.code(), Some(124), "{case} save never ended");
        assert!(output.status.success(), "{case} save failed: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }
    Ok(())
}

fn check_nested_load(reduces: bool) -> Result<(), Box<dyn Error>> {
    let files = layers::SectionFiles::for_section(OUTER);
    let original = format!("(height: {LOADS_NESTED})");
    fs::write(&files.user, &original)?;

    let edited = Outer {
        height: LOADS_NESTED,
        width: 7,
    };
    save(OUTER, &edited)?;

    assert!(fs::read_to_string(path_for(NESTED))?.starts_with(USER_FILE_HEADER));
    let saved: Outer = load(OUTER);
    assert_eq!((saved.height, saved.width), (LOADS_NESTED, 7));
    assert_eq!(files.reduced_marker.exists(), reduces);
    let backup = files.user.with_extension("ron.before-layers");
    assert_eq!(backup.exists(), reduces);
    if reduces {
        assert_eq!(fs::read_to_string(backup)?, original);
    }
    Ok(())
}

/// Another program writes the section while the save checks the old text.
fn check_overtaken_save() -> Result<(), Box<dyn Error>> {
    fs::write(path_for(OUTER), format!("(height: {OVERTAKEN})"))?;
    let saved = save(OUTER, &Outer::default());
    assert!(matches!(saved, Err(error) if error.kind() == io::ErrorKind::InvalidData));
    assert_eq!(fs::read_to_string(path_for(OUTER))?, NEWER_EDIT);
    Ok(())
}

fn check_contended_save() -> Result<(), Box<dyn Error>> {
    fs::write(path_for(OUTER), format!("(height: {CHANGING})"))?;
    let saved = save(OUTER, &Outer::default());
    assert!(matches!(saved, Err(error) if error.kind() == io::ErrorKind::WouldBlock));
    let latest = fs::read_to_string(path_for(OUTER))?;
    assert!(latest.starts_with("(height: ") && latest != format!("(height: {CHANGING})"));
    Ok(())
}
