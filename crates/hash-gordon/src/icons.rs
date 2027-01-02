use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use hash_gordon_core::{
    Mark, Platform, Status, app_ico, app_svg, ico, mime_name, mime_package, svg,
};

use crate::Error;
use crate::autostart::text;
use crate::desktop::quiet;
use crate::places::platform;
use crate::waits::{self, QUICK};
use crate::{Change, files, registry};

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

const APP_FILE: &str = "hash-gordon.ico";

pub(crate) fn app_place(history: &Path) -> PathBuf {
    history.with_file_name("icons").join(APP_FILE)
}

#[doc = include_str!("../docs/api/file_icons.md")]
pub fn file_icons(change: Change) -> Result<String, Error> {
    let env = |name: &str| std::env::var_os(name);
    changed((platform(), &env), change)
}

fn changed((platform, env): (Platform, Env<'_>), change: Change) -> Result<String, Error> {
    match platform {
        Platform::Windows => windows_icons(env, Path::new("reg"), change),
        Platform::Linux => linux_icons(env, change),
    }
}

fn linux_icons(env: Env<'_>, change: Change) -> Result<String, Error> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let home = || set("HOME").map(|home| home.join(".local/share"));
    let data = set("XDG_DATA_HOME").or_else(home).ok_or(Error::NoIconPlace)?;
    for (place, content) in linux_files(&data) {
        placed(&place, content.as_bytes(), change)?;
    }
    refreshed(&data);
    Ok(done(change, &data))
}

fn linux_files(data: &Path) -> Vec<(PathBuf, String)> {
    let drawn = data.join("icons/hicolor/scalable/mimetypes");
    let icon = |mark: Mark| (drawn.join(mime_name(mark) + ".svg"), svg(mark));
    let package = (data.join("mime/packages/hash-gordon.xml"), mime_package());
    let app = (data.join("icons/hicolor/scalable/apps/hash-gordon.svg"), app_svg(Status::Idle));
    Mark::ALL.map(icon).into_iter().chain([package, app]).collect()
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

fn windows_icons(env: Env<'_>, reg: &Path, change: Change) -> Result<String, Error> {
    let history = files::history_place(None, env)?;
    let folder = history.with_file_name("icons");
    app_files(&folder, change)?;
    for mark in Mark::ALL {
        marked(reg, (&folder, mark), change)?;
    }
    Ok(done(change, &folder))
}

fn marked(reg: &Path, (folder, mark): (&Path, Mark), change: Change) -> Result<(), Error> {
    let icon = folder.join(format!("{}.ico", mark.key()));
    placed(&icon, &ico(mark), change)?;
    associated(reg, (mark, &icon), change)
}

// WHY: the tray writes the live ones itself and may already show them, so they only go on removal
fn app_files(folder: &Path, change: Change) -> Result<(), Error> {
    placed(&folder.join(APP_FILE), &app_ico(Status::Idle), change)?;
    if change == Change::Remove {
        placed(&folder.join("live.ico"), &[], change)?;
        placed(&folder.join("live.txt"), &[], change)?;
    }
    Ok(())
}

fn placed(place: &Path, content: &[u8], change: Change) -> Result<(), Error> {
    let written = match change {
        Change::Install => {
            let folder = place.parent().unwrap_or(place);
            fs::create_dir_all(folder).and_then(|()| fs::write(place, content))
        }
        // WHY: what is not there is as removed as it can be
        Change::Remove => fs::remove_file(place).or(Ok(())),
    };
    written.map_err(Error::at(place))
}

fn associated(reg: &Path, (mark, icon): (Mark, &Path), change: Change) -> Result<(), Error> {
    let kind = format!("HashGordon.{}", mark.key());
    let extension = format!(r"HKCU\Software\Classes\.hg-{}", mark.key());
    let keys = [extension, format!(r"HKCU\Software\Classes\{kind}")];
    if change == Change::Install {
        return classed(reg, (&keys, &kind), icon);
    }
    forgotten(reg, &keys);
    Ok(())
}

fn classed(
    reg: &Path,
    ([extension, class], kind): (&[String; 2], &str),
    icon: &Path,
) -> Result<(), Error> {
    added(reg, extension, kind)?;
    added(reg, &format!(r"{class}\DefaultIcon"), &text(icon)?)?;
    added(reg, &format!(r"{class}\shell\open\command"), "notepad.exe \"%1\"")
}

// WHY: a key that was never added is not there to delete
fn forgotten(reg: &Path, keys: &[String]) {
    for key in keys {
        drop(registry::ran(reg, &["delete", key, "/f"]));
    }
}

fn added(reg: &Path, key: &str, value: &str) -> Result<(), Error> {
    registry::ran(reg, &["add", key, "/ve", "/d", value, "/f"]).map(drop)
}

fn done(change: Change, place: &Path) -> String {
    let what = match change {
        Change::Install => "installed",
        Change::Remove => "removed",
    };
    format!("record file icons {what}: {}\n", place.display())
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests;
