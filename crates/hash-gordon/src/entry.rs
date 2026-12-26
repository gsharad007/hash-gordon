use std::ffi::OsString;
use std::{fs, io};

use hash_gordon_core::desktop_entry;

use std::path::{Path, PathBuf};

fn place(env: &dyn Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let home = || set("HOME").map(|home| home.join(".config"));
    let config = set("XDG_CONFIG_HOME").or_else(home);
    let config = config.ok_or("no home folder for the startup entry")?;
    Ok(config.join("autostart").join("hash-gordon.desktop"))
}

pub(crate) fn enabled(env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    place(env).is_ok_and(|place| place.is_file())
}

pub(crate) fn enable(
    words: &[String],
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<String, String> {
    let entry = desktop_entry(words).ok_or("a path cannot be quoted in a startup entry")?;
    let place = place(env)?;
    write(&place, &entry).map_err(|error| format!("{}: {error}", place.display()))?;
    Ok(place.display().to_string())
}

fn write(place: &Path, entry: &str) -> io::Result<()> {
    if let Some(folder) = place.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(place, entry)
}

pub(crate) fn disable(env: &dyn Fn(&str) -> Option<OsString>) -> Result<String, String> {
    let place = place(env)?;
    match fs::remove_file(&place) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(format!("{}: {error}", place.display()))
        }
        _ => Ok(place.display().to_string()),
    }
}
