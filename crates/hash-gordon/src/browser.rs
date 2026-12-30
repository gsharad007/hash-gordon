use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hash_gordon_core::{NATIVE_NAME, Platform, native_manifest};

use crate::Error;
use crate::autostart::text;
use crate::places::platform;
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

fn unix_places(env: Env<'_>) -> Result<Vec<PathBuf>, Error> {
    let home = env("HOME").map(PathBuf::from).filter(|path| path.is_absolute());
    let home = home.ok_or(Error::NoBrowserPlace)?;
    Ok(FOLDERS.iter().map(|folder| home.join(folder).join(file_name())).collect())
}

fn windows_place(env: Env<'_>) -> Result<PathBuf, Error> {
    let history = files::history_place(None, env)?;
    Ok(history.with_file_name(file_name()))
}

fn places(platform: Platform, env: Env<'_>) -> Result<Vec<PathBuf>, Error> {
    match platform {
        Platform::Windows => windows_place(env).map(|place| vec![place]),
        Platform::Linux => unix_places(env),
    }
}

fn write(place: &Path, text: &str) -> Result<(), Error> {
    let written =
        fs::create_dir_all(place.parent().unwrap_or(place)).and_then(|()| fs::write(place, text));
    written.map_err(Error::at(place))
}

fn registered(reg: &Path, place: &Path) -> Result<(), Error> {
    let place = text(place)?;
    let add = |key| registry::ran(reg, &["add", key, "/ve", "/d", &place, "/f"]).map(drop);
    KEYS.into_iter().try_for_each(add)
}

fn host_beside(program: &Path) -> Result<PathBuf, Error> {
    let name = ["hash-gordon-host", std::env::consts::EXE_SUFFIX].concat();
    let host = program.with_file_name(name);
    let missing = || Error::NoHelper(host.clone());
    host.is_file().then(|| host.clone()).ok_or_else(missing)
}

pub(crate) fn install(outside: &Outside<'_>) -> Result<Report, Error> {
    let host = host_beside(outside.program)?;
    let manifest = native_manifest(&text(&host)?);
    let places = places(platform(), outside.env)?;
    let text = places.iter().map(|place| placed(place, &manifest)).collect::<Result<_, _>>()?;
    Ok(Report { code: 0, text })
}

fn placed(place: &Path, manifest: &str) -> Result<String, Error> {
    write(place, manifest)?;
    if cfg!(windows) {
        registered(Path::new("reg"), place)?;
    }
    Ok(format!("browser helper registered: {}\n", place.display()))
}

pub(crate) fn remove(env: Env<'_>) -> Result<Report, Error> {
    places(platform(), env)?.iter().try_for_each(|place| removed(place))?;
    if cfg!(windows) {
        // WHY: a key that was never added is not there to delete
        drop(unregistered(Path::new("reg")));
    }
    Ok(Report { code: 0, text: "browser helper removed\n".to_owned() })
}

fn removed(place: &Path) -> Result<(), Error> {
    match fs::remove_file(place) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(Error::at(place)(error)),
        _ => Ok(()),
    }
}

fn unregistered(reg: &Path) -> Result<(), Error> {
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

    use hash_gordon_core::Platform;

    use super::{places, registered, unregistered};

    #[test]
    fn windows_keeps_the_manifest_with_the_history() {
        let env = |name: &str| (name == "LOCALAPPDATA").then(|| OsString::from("/local"));
        let expected = PathBuf::from("/local/hash-gordon/hash_gordon.json");
        assert_eq!(places(Platform::Windows, &env).expect("found"), [expected], "one place");
        assert!(places(Platform::Windows, &|_| None).is_err(), "no home");
        assert!(places(Platform::Linux, &|_| None).is_err(), "no home");
    }

    #[test]
    fn the_registry_is_asked_and_its_refusal_is_an_error() {
        let (good, bad) = (Path::new("/bin/true"), Path::new("/bin/false"));
        assert!(registered(good, Path::new("m.json")).is_ok(), "added");
        assert!(registered(bad, Path::new("m.json")).is_err(), "refused");
        assert!(unregistered(good).is_ok(), "deleted");
        assert!(unregistered(bad).is_err(), "refused");
    }
}
