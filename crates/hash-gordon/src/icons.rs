use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use hash_gordon_core::{Mark, ico, mime_name, mime_package, svg};

use crate::desktop::quiet;
use crate::waits::{self, QUICK};
use crate::{files, registry};

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

#[doc = include_str!("../docs/api/file_icons.md")]
pub fn file_icons(install: bool) -> Result<String, String> {
    let env = |name: &str| std::env::var_os(name);
    changed((cfg!(windows), &env), install)
}

fn changed((windows, env): (bool, Env<'_>), install: bool) -> Result<String, String> {
    if windows { windows_icons(env, Path::new("reg"), install) } else { linux_icons(env, install) }
}

fn linux_icons(env: Env<'_>, install: bool) -> Result<String, String> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let home = || set("HOME").map(|home| home.join(".local/share"));
    let data = set("XDG_DATA_HOME").or_else(home).ok_or("no home folder for the icons")?;
    for (place, content) in linux_files(&data) {
        placed(&place, content.as_bytes(), install)?;
    }
    refreshed(&data);
    Ok(done(install, &data))
}

fn linux_files(data: &Path) -> Vec<(PathBuf, String)> {
    let drawn = data.join("icons/hicolor/scalable/mimetypes");
    let icon = |mark: Mark| (drawn.join(mime_name(mark) + ".svg"), svg(mark));
    let package = (data.join("mime/packages/hash-gordon.xml"), mime_package());
    Mark::ALL.map(icon).into_iter().chain([package]).collect()
}

// WHY: a desktop without these finds the files at its next start
fn refreshed(data: &Path) {
    let types = ("update-mime-database", data.join("mime"));
    let icons = ("gtk-update-icon-cache", data.join("icons/hicolor"));
    for (program, folder) in [types, icons] {
        let mut command = Command::new(program);
        command.arg(folder).stdout(Stdio::null()).stderr(Stdio::null());
        drop(waits::status(quiet(&mut command), QUICK));
    }
}

fn windows_icons(env: Env<'_>, reg: &Path, install: bool) -> Result<String, String> {
    let history = files::history_place(None, env)?;
    let folder = history.with_file_name("icons");
    for mark in Mark::ALL {
        let icon = folder.join(format!("{}.ico", mark.key()));
        placed(&icon, &ico(mark), install)?;
        associated(reg, (mark, &icon), install)?;
    }
    Ok(done(install, &folder))
}

fn placed(place: &Path, content: &[u8], install: bool) -> Result<(), String> {
    let written = if install {
        let folder = place.parent().unwrap_or(place);
        fs::create_dir_all(folder).and_then(|()| fs::write(place, content))
    } else {
        fs::remove_file(place).or(Ok(()))
    };
    written.map_err(|error| format!("{}: {error}", place.display()))
}

fn associated(reg: &Path, (mark, icon): (Mark, &Path), install: bool) -> Result<(), String> {
    let kind = format!("HashGordon.{}", mark.key());
    let extension = format!(r"HKCU\Software\Classes\.hg-{}", mark.key());
    let keys = [extension, format!(r"HKCU\Software\Classes\{kind}")];
    if install {
        return classed(reg, (&keys, &kind), icon);
    }
    forgotten(reg, &keys);
    Ok(())
}

fn classed(
    reg: &Path,
    ([extension, class], kind): (&[String; 2], &str),
    icon: &Path,
) -> Result<(), String> {
    added(reg, extension, kind)?;
    added(reg, &format!(r"{class}\DefaultIcon"), &icon.to_string_lossy())?;
    added(reg, &format!(r"{class}\shell\open\command"), "notepad.exe \"%1\"")
}

// WHY: a key that was never added is not there to delete
fn forgotten(reg: &Path, keys: &[String]) {
    for key in keys {
        drop(registry::ran(reg, &["delete", key, "/f"]));
    }
}

fn added(reg: &Path, key: &str, value: &str) -> Result<(), String> {
    registry::ran(reg, &["add", key, "/ve", "/d", value, "/f"]).map(drop)
}

fn done(install: bool, place: &Path) -> String {
    let what = if install { "installed" } else { "removed" };
    format!("record file icons {what}: {}\n", place.display())
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests;
