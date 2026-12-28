use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hash_gordon_core::{NATIVE_NAME, native_manifest};

use crate::{Outside, Report, files, registry};

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

const FOLDERS: [&str; 2] = [".librewolf/native-messaging-hosts", ".mozilla/native-messaging-hosts"];

// WHY: Firefox reads the first; LibreWolf has been said to read the second, which costs nothing
const KEYS: [&str; 2] = [
    r"HKCU\Software\Mozilla\NativeMessagingHosts\hash_gordon",
    r"HKCU\Software\LibreWolf\NativeMessagingHosts\hash_gordon",
];

fn file_name() -> String {
    [NATIVE_NAME, ".json"].concat()
}

fn unix_places(env: Env<'_>) -> Result<Vec<PathBuf>, String> {
    let home = env("HOME").map(PathBuf::from).filter(|path| path.is_absolute());
    let home = home.ok_or("no home folder for the browser")?;
    Ok(FOLDERS.iter().map(|folder| home.join(folder).join(file_name())).collect())
}

fn windows_place(env: Env<'_>) -> Result<PathBuf, String> {
    let history = files::history_place(None, env)?;
    Ok(history.with_file_name(file_name()))
}

fn places(windows: bool, env: Env<'_>) -> Result<Vec<PathBuf>, String> {
    if windows { windows_place(env).map(|place| vec![place]) } else { unix_places(env) }
}

fn write(place: &Path, text: &str) -> Result<(), String> {
    let written =
        fs::create_dir_all(place.parent().unwrap_or(place)).and_then(|()| fs::write(place, text));
    written.map_err(|error| format!("{}: {error}", place.display()))
}

fn registered(reg: &Path, place: &Path) -> Result<(), String> {
    let place = place.to_string_lossy();
    let add = |key| registry::ran(reg, &["add", key, "/ve", "/d", &place, "/f"]).map(drop);
    KEYS.into_iter().try_for_each(add)
}

fn host_beside(program: &Path) -> Result<PathBuf, String> {
    let name = ["hash-gordon-host", std::env::consts::EXE_SUFFIX].concat();
    let host = program.with_file_name(name);
    let missing = || format!("{}: the browser helper is not there", host.display());
    host.is_file().then(|| host.clone()).ok_or_else(missing)
}

pub(crate) fn install(outside: &Outside<'_>) -> Result<Report, String> {
    let host = host_beside(outside.program)?;
    let manifest = native_manifest(&host.to_string_lossy());
    let places = places(cfg!(windows), outside.env)?;
    let text = places.iter().map(|place| placed(place, &manifest)).collect::<Result<_, _>>()?;
    Ok(Report { code: 0, text })
}

fn placed(place: &Path, manifest: &str) -> Result<String, String> {
    write(place, manifest)?;
    if cfg!(windows) {
        registered(Path::new("reg"), place)?;
    }
    Ok(format!("browser helper registered: {}\n", place.display()))
}

pub(crate) fn remove(env: Env<'_>) -> Result<Report, String> {
    places(cfg!(windows), env)?.iter().try_for_each(|place| removed(place))?;
    if cfg!(windows) {
        // WHY: a key that was never added is not there to delete
        drop(unregistered(Path::new("reg")));
    }
    Ok(Report { code: 0, text: "browser helper removed\n".to_owned() })
}

fn removed(place: &Path) -> Result<(), String> {
    match fs::remove_file(place) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {error}", place.display()))
        }
        _ => Ok(()),
    }
}

fn unregistered(reg: &Path) -> Result<(), String> {
    // WHY: every key is tried, whatever became of the one before
    let deleted = KEYS.map(|key| registry::ran(reg, &["delete", key, "/f"]).map(drop));
    deleted.into_iter().collect()
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::{places, registered, unregistered};

    #[test]
    fn windows_keeps_the_manifest_with_the_history() {
        let env = |name: &str| (name == "LOCALAPPDATA").then(|| OsString::from("/local"));
        let expected = PathBuf::from("/local/hash-gordon/hash_gordon.json");
        assert_eq!(places(true, &env), Ok(vec![expected]), "one place");
        assert!(places(true, &|_| None).is_err() && places(false, &|_| None).is_err(), "no home");
    }

    #[test]
    fn the_registry_is_asked_and_its_refusal_is_an_error() {
        let (good, bad) = (Path::new("/bin/true"), Path::new("/bin/false"));
        assert_eq!(registered(good, Path::new("m.json")), Ok(()), "added");
        assert!(registered(bad, Path::new("m.json")).is_err(), "refused");
        assert_eq!(unregistered(good), Ok(()), "deleted");
        assert!(unregistered(bad).is_err(), "refused");
    }
}
