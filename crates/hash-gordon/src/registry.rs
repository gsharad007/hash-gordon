use std::path::Path;
use std::process::Command;

use hash_gordon_core::run_value;

use crate::desktop::quiet;
use crate::waits::{self, QUICK};

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub(crate) fn enable(reg: &Path, words: &[String]) -> Result<String, String> {
    let value = run_value(words).ok_or("a path cannot be quoted in a startup entry")?;
    ran(reg, &added(&value))
}

pub(crate) fn disable(reg: &Path) -> Result<String, String> {
    ran(reg, &deleted())
}

const fn added(value: &str) -> [&str; 9] {
    ["add", KEY, "/v", "hash-gordon", "/t", "REG_SZ", "/d", value, "/f"]
}

const fn deleted() -> [&'static str; 5] {
    ["delete", KEY, "/v", "hash-gordon", "/f"]
}

pub(crate) fn enabled(reg: &Path) -> bool {
    ran(reg, &["query", KEY, "/v", "hash-gordon"]).is_ok()
}

pub(crate) fn ran(reg: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new(reg);
    let done = waits::output(quiet(&mut command).args(args), QUICK);
    let done = done.map_err(|error| format!("reg could not be run: {error}"))?;
    done.status.success().then(|| KEY.to_owned()).ok_or_else(|| "reg failed".to_owned())
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests {
    use std::path::Path;

    use super::{KEY, added, deleted, disable, enable, enabled};

    #[test]
    fn the_run_key_is_what_is_added_and_deleted() {
        assert_eq!(added("w").join(" "), format!("add {KEY} /v hash-gordon /t REG_SZ /d w /f"));
        assert_eq!(deleted().join(" "), format!("delete {KEY} /v hash-gordon /f"));
    }

    #[test]
    fn a_reg_that_succeeds_names_the_key() {
        let reg = Path::new("/bin/true");
        assert_eq!(enable(reg, &["w".to_owned()]), Ok(KEY.to_owned()), "added");
        assert_eq!(disable(reg), Ok(KEY.to_owned()), "deleted");
    }

    #[test]
    fn starting_at_login_is_what_reg_finds() {
        assert!(enabled(Path::new("/bin/true")), "found");
        assert!(!enabled(Path::new("/bin/false")), "not found");
    }

    #[test]
    fn a_failing_or_missing_reg_is_an_error() {
        assert_eq!(disable(Path::new("/bin/false")), Err("reg failed".to_owned()), "failed");
        assert!(disable(Path::new("/nonexistent/reg")).is_err(), "missing");
        assert!(enable(Path::new("/bin/true"), &["\"".to_owned()]).is_err(), "unquotable");
    }
}
