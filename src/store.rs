//! Files in the data folder. Written so that a full disk or a crash never leaves half a file, and
//! read so that a damaged file, or one from a newer Mangarove, never stops the server and never
//! loses what it held: a copy is kept, and Settings says so.
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::{io::Write, path::{Path, PathBuf}, sync::Mutex};

/// What went wrong with saved files since the start, for Settings.
static NOTICES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn notices() -> Vec<String> {
    NOTICES.lock().unwrap().clone()
}

fn notice(text: String) {
    eprintln!("{text}");
    NOTICES.lock().unwrap().push(text);
}

fn name(file: &Path) -> String {
    file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn beside(file: &Path, suffix: &str) -> PathBuf {
    file.with_file_name(format!("{}{suffix}", name(file)))
}

/// How a file of a kind is brought up to date.
pub struct Format {
    /// The version written now; files without one are version 0.
    pub version: u64,
    /// Changes a file of the given version into the next one.
    pub upgrade: fn(u64, &mut Value),
}

/// For files that hold no version, such as plain maps.
pub const PLAIN: Format = Format { version: 0, upgrade: |_, _| {} };

/// Reads a file. Missing gives the default. Damaged gives the default too, after keeping a copy.
/// From a newer version: what is understood is kept, and the file is copied before it is ever
/// written over, so going back to that version loses nothing.
pub fn read<T: DeserializeOwned + Default>(file: &Path, format: &Format) -> T {
    let Ok(bytes) = std::fs::read(file) else { return T::default() };
    let parsed = serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string()).and_then(|mut value| {
        let found = value.get("version").and_then(Value::as_u64).filter(|_| format.version > 0).unwrap_or(0);
        if found > format.version {
            let copy = beside(file, &format!(".v{found}"));
            if !copy.exists() {
                let _ = std::fs::copy(file, &copy);
            }
            notice(format!(
                "{} was written by a newer Mangarove (format {found}, this one knows {}). What this version understands is used; the file as it was is kept as {}.",
                name(file), format.version, name(&copy)
            ));
        }
        for from in found..format.version {
            (format.upgrade)(from, &mut value);
        }
        serde_json::from_value::<T>(value).map_err(|e| e.to_string())
    });
    match parsed {
        Ok(value) => value,
        Err(cause) => {
            let stamp = jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S").to_string();
            let copy = beside(file, &format!(".damaged-{stamp}"));
            let kept = std::fs::rename(file, &copy).is_ok();
            notice(format!(
                "{} could not be read ({cause}), so Mangarove started without it.{}",
                name(file),
                if kept { format!(" The file is kept as {}.", name(&copy)) } else { String::new() }
            ));
            T::default()
        }
    }
}

/// Writes a file whole or not at all: a partial copy first, flushed to the disk, then put in place.
/// On a full disk the old file stays as it was.
pub fn write<T: Serialize>(file: &Path, value: &T) -> Result<(), String> {
    write_bytes(file, &serde_json::to_vec(value).map_err(|e| e.to_string())?)
}

pub fn write_bytes(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let partial = beside(file, ".part");
    let written = (|| {
        // Only Mangarove's user may read these: several hold keys and secrets.
        use std::os::unix::fs::OpenOptionsExt;
        let mut out = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&partial)?;
        out.write_all(bytes)?;
        out.sync_all()?;
        std::fs::rename(&partial, file)?;
        // The rename itself lasts once the folder is on the disk too.
        if let Some(dir) = file.parent() {
            let _ = std::fs::File::open(dir).and_then(|d| d.sync_all());
        }
        Ok::<_, std::io::Error>(())
    })();
    written.map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        format!("saving {}: {e}", name(file))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
    #[serde(default)]
    struct Kept {
        version: u64,
        name: String,
        count: u32,
    }

    const KEPT: Format = Format {
        version: 2,
        // Version 1 called it "title".
        upgrade: |from, value| {
            if from == 1 {
                if let Some(title) = value.as_object_mut().and_then(|o| o.remove("title")) {
                    value["name"] = title;
                }
            }
        },
    };

    fn folder(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mangarove-store-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_is_the_default_and_writing_reads_back() {
        let file = folder("plain").join("kept.json");
        assert_eq!(read::<Kept>(&file, &KEPT), Kept::default());
        let kept = Kept { version: 2, name: "a".into(), count: 3 };
        write(&file, &kept).unwrap();
        assert_eq!(read::<Kept>(&file, &KEPT), kept);
        assert!(!beside(&file, ".part").exists());
    }

    #[test]
    fn older_files_are_brought_up_to_date() {
        let file = folder("older").join("kept.json");
        std::fs::write(&file, r#"{"version":1,"title":"old name","count":4}"#).unwrap();
        assert_eq!(read::<Kept>(&file, &KEPT), Kept { version: 1, name: "old name".into(), count: 4 });
        std::fs::write(&file, r#"{"count":5}"#).unwrap();
        assert_eq!(read::<Kept>(&file, &KEPT).count, 5);
    }

    #[test]
    fn a_damaged_file_is_kept_and_the_server_starts() {
        let dir = folder("damaged");
        let file = dir.join("kept.json");
        std::fs::write(&file, b"{\"name\": \"cut off").unwrap();
        assert_eq!(read::<Kept>(&file, &KEPT), Kept::default());
        let copies: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        assert!(copies.iter().any(|c| c.starts_with("kept.json.damaged-")), "{copies:?}");
        assert_eq!(std::fs::read(dir.join(&copies[0])).unwrap(), b"{\"name\": \"cut off");
        assert!(notices().iter().any(|n| n.starts_with("kept.json could not be read")));
        // A file of the wrong shape counts as damaged too.
        std::fs::write(&file, b"[1, 2]").unwrap();
        assert_eq!(read::<Kept>(&file, &KEPT), Kept::default());
    }

    #[test]
    fn a_newer_file_is_used_and_copied_before_it_is_written_over() {
        let dir = folder("newer");
        let file = dir.join("kept.json");
        let newer = r#"{"version":9,"name":"n","count":1,"later":true}"#;
        std::fs::write(&file, newer).unwrap();
        let kept: Kept = read(&file, &KEPT);
        assert_eq!((kept.name.as_str(), kept.count), ("n", 1));
        assert_eq!(std::fs::read_to_string(dir.join("kept.json.v9")).unwrap(), newer);
        assert!(notices().iter().any(|n| n.contains("newer Mangarove")));
    }

    #[test]
    fn a_failed_write_leaves_the_old_file() {
        let dir = folder("full");
        let file = dir.join("kept.json");
        write(&file, &Kept { name: "safe".into(), ..Kept::default() }).unwrap();
        // A folder where the partial copy should go makes writing fail, as a full disk would.
        std::fs::create_dir(beside(&file, ".part")).unwrap();
        assert!(write(&file, &Kept { name: "lost".into(), ..Kept::default() }).is_err());
        assert_eq!(read::<Kept>(&file, &KEPT).name, "safe");
    }

    #[test]
    fn only_mangarove_may_read_what_it_keeps() {
        use std::os::unix::fs::PermissionsExt;
        let file = std::env::temp_dir().join(format!("mangarove-mode-{}", std::process::id()));
        write_bytes(&file, b"secret").unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o077, 0);
        let _ = std::fs::remove_file(&file);
    }
}
