use std::path::Path;
use std::process::Command;

use hash_gordon_core::run_value;

use crate::desktop::quiet;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub(crate) fn enable(reg: &Path, words: &[String]) -> Result<String, String> {
    let value = run_value(words).ok_or("a path cannot be quoted in a startup entry")?;
    ran(reg, &["add", KEY, "/v", "hash-gordon", "/t", "REG_SZ", "/d", &value, "/f"])
}

pub(crate) fn disable(reg: &Path) -> Result<String, String> {
    ran(reg, &["delete", KEY, "/v", "hash-gordon", "/f"])
}

fn ran(reg: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new(reg);
    let done = quiet(&mut command).args(args).output();
    let done = done.map_err(|error| format!("reg could not be run: {error}"))?;
    done.status.success().then(|| KEY.to_owned()).ok_or_else(|| "reg failed".to_owned())
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use super::{KEY, disable, enable};

    fn fake(folder: &tempfile::TempDir, status: u8) -> PathBuf {
        let (reg, said) = (folder.path().join("reg"), folder.path().join("said"));
        let script = format!("#!/bin/sh\necho \"$@\" > '{}'\nexit {status}\n", said.display());
        fs::write(&reg, script).expect("written");
        fs::set_permissions(&reg, fs::Permissions::from_mode(0o755)).expect("executable");
        reg
    }

    fn said(folder: &tempfile::TempDir) -> String {
        fs::read_to_string(folder.path().join("said")).expect("it ran")
    }

    #[test]
    fn the_run_key_is_added_and_deleted() {
        let folder = tempfile::tempdir().expect("a folder");
        let reg = fake(&folder, 0);
        assert_eq!(enable(&reg, &["w".to_owned()]), Ok(KEY.to_owned()), "added");
        assert!(said(&folder).starts_with("add HKCU"), "{}", said(&folder));
        assert!(said(&folder).contains("/d \"w\" /f"), "{}", said(&folder));
        assert_eq!(disable(&reg), Ok(KEY.to_owned()), "deleted");
        assert!(said(&folder).starts_with("delete HKCU"), "{}", said(&folder));
    }

    #[test]
    fn a_failing_or_missing_reg_is_an_error() {
        let folder = tempfile::tempdir().expect("a folder");
        assert_eq!(disable(&fake(&folder, 1)), Err("reg failed".to_owned()), "failed");
        assert!(disable(&folder.path().join("absent")).is_err(), "missing");
    }
}
