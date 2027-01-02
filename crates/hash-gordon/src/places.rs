use std::ffi::OsString;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf, absolute};

use hash_gordon_core::{App, Format, KNOWN_FOLDERS, Platform, Settings};

const LARGEST_SETTINGS: u64 = 8 << 20;

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

pub(crate) type Place = (String, PathBuf);

pub(crate) const fn platform() -> Platform {
    if cfg!(windows) { Platform::Windows } else { Platform::Linux }
}

fn set(env: Env<'_>, name: &str) -> Option<PathBuf> {
    env(name).map(PathBuf::from).filter(|path| path.is_absolute())
}

fn home_of(env: Env<'_>) -> Option<PathBuf> {
    set(env, "HOME").or_else(|| set(env, "USERPROFILE"))
}

pub(crate) fn usual(env: Env<'_>) -> Option<PathBuf> {
    let home = || home_of(env).map(|home| home.join("Downloads"));
    set(env, "XDG_DOWNLOAD_DIR").or_else(|| named_by_desktop(env)).or_else(home)
}

// WHY: a desktop in another language names the folder in this file, and not in the environment
fn named_by_desktop(env: Env<'_>) -> Option<PathBuf> {
    let home = home_of(env)?;
    let config = set(env, "XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
    let text = small_text(&config.join("user-dirs.dirs"))?;
    let named = Format::UserDirs.folders(&text, &home.to_string_lossy()).pop()?;
    Some(PathBuf::from(named)).filter(|folder| folder.is_dir())
}

// WHY: the settings page takes a folder as it is typed, where no shell has read the ~
fn expanded(folder: &str, env: Env<'_>) -> PathBuf {
    let rest = folder
        .strip_prefix('~')
        .filter(|rest| matches!(rest.chars().next(), None | Some('/' | '\\')));
    let under = rest.zip(home_of(env));
    under.map_or_else(
        || folder.into(),
        |(rest, home)| home.join(rest.trim_start_matches(['/', '\\'])),
    )
}

pub(crate) fn places(settings: &Settings, env: Env<'_>) -> Vec<Place> {
    let mut places = chosen(settings, env);
    if settings.detect {
        places.extend(detected(platform(), env));
    }
    let mut seen = Vec::new();
    places.retain(|(_, folder)| folder.is_dir() && first(&mut seen, folder));
    places
}

fn first(seen: &mut Vec<PathBuf>, folder: &Path) -> bool {
    let new = !seen.iter().any(|one| one == folder);
    seen.extend(new.then(|| folder.to_owned()));
    new
}

fn chosen(settings: &Settings, env: Env<'_>) -> Vec<Place> {
    if settings.folders.is_empty() {
        return usual(env).map(|folder| ("Downloads".to_owned(), folder)).into_iter().collect();
    }
    // WHY: only an empty entry has no whole path, and it names no folder
    let whole = |folder: &String| absolute(expanded(folder, env)).ok();
    let folders = settings.folders.iter().filter_map(whole);
    folders.map(|folder| ("chosen".to_owned(), folder)).collect()
}

pub(crate) fn detected(platform: Platform, env: Env<'_>) -> Vec<Place> {
    let Some(home) = home_of(env) else { return Vec::new() };
    let apps = platform.apps().iter().flat_map(|app| named(app, &home));
    let mut places: Vec<Place> = apps.collect();
    let known = KNOWN_FOLDERS.iter().map(|(app, folder)| ((*app).to_owned(), home.join(folder)));
    places.extend(known);
    places.retain(|(_, folder)| folder.is_dir());
    places
}

fn named(app: &App, home: &Path) -> Vec<Place> {
    let text_of = home.to_string_lossy();
    let texts = settings_files(app, home).into_iter().filter_map(|file| small_text(&file));
    let folders = texts.flat_map(|text| app.format.folders(&text, &text_of));
    folders.map(|folder| (app.name.to_owned(), PathBuf::from(folder))).collect()
}

fn settings_files(app: &App, home: &Path) -> Vec<PathBuf> {
    let root = home.join(app.root);
    if !app.nested {
        return vec![root.join(app.file)];
    }
    let inside = fs::read_dir(root).into_iter().flatten().flatten();
    let mut files: Vec<PathBuf> = inside.map(|entry| entry.path().join(app.file)).collect();
    files.sort();
    files
}

// WHY: an app whose settings cannot be read names no folder, which is no fault of ours
fn small_text(place: &Path) -> Option<String> {
    let file = fs::File::open(place).ok().filter(|_| place.is_file())?;
    let mut text = String::new();
    file.take(LARGEST_SETTINGS).read_to_string(&mut text).ok()?;
    Some(text)
}
