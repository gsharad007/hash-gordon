use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hash_gordon_core::exec_value;

use super::ADD;
use crate::after::gone;
use crate::autostart::text;
use crate::{Change, Error};

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

type Verb = (&'static str, &'static str);

const SCANS: Verb = ("scan", "Scan");
const ADDS: Verb = ("add", ADD);
// WHY: COSMIC keeps every action in one file, so only a file that starts so is ours to change
pub(super) const OURS: &str = "// Hash Gordon\n";

struct Entry {
    place: PathBuf,
    text: String,
    runs: bool,
}

struct Homes {
    data: PathBuf,
    cosmic: PathBuf,
}

fn folder(env: Env<'_>, name: &str, usual: &str) -> Result<PathBuf, Error> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let home = || set("HOME").map(|home| home.join(usual));
    set(name).or_else(home).ok_or(Error::NoMenuPlace)
}

impl Homes {
    fn of(env: Env<'_>) -> Result<Self, Error> {
        let data = folder(env, "XDG_DATA_HOME", ".local/share")?;
        let cosmic = folder(env, "XDG_CONFIG_HOME", ".config")?.join("cosmic");
        Ok(Self { data, cosmic })
    }

    fn actions(&self) -> PathBuf {
        self.cosmic.join("com.system76.CosmicFiles/v1/context_actions")
    }

    fn theirs(&self) -> bool {
        fs::read_to_string(self.actions()).is_ok_and(|found| !found.starts_with(OURS))
    }
}

pub(super) fn changed((env, program): (Env<'_>, &Path), change: Change) -> Result<String, Error> {
    let homes = Homes::of(env)?;
    let exec = exec_value(&[text(program)?]).ok_or(Error::Unquotable)?;
    let mut all = entries(&homes.data, &exec);
    all.extend(cosmic(&homes, &exec));
    for entry in &all {
        placed(entry, change).map_err(Error::at(&entry.place))?;
    }
    Ok(said(&homes))
}

fn said(homes: &Homes) -> String {
    let menus = "the right-click menu of Dolphin, Nemo, Nautilus";
    let rest = match (homes.theirs(), homes.cosmic.is_dir()) {
        (true, _) => " is set\nCOSMIC Files already has actions of yours, which are left alone",
        (false, true) => " and COSMIC Files (restart it) is set",
        (false, false) => " is set",
    };
    format!("{menus}{rest}\n")
}

fn cosmic(homes: &Homes, exec: &str) -> Option<Entry> {
    let wanted = homes.cosmic.is_dir() && !homes.theirs();
    let entry = || Entry { place: homes.actions(), text: actions(exec), runs: false };
    wanted.then(entry)
}

fn entries(data: &Path, exec: &str) -> Vec<Entry> {
    let dolphin = [
        ("files", "application/octet-stream", &[SCANS][..]),
        ("folders", "inode/directory", &[SCANS, ADDS][..]),
    ];
    let dolphin = dolphin.into_iter().map(|menu| service(data, menu, exec));
    let each = [(SCANS, "any;"), (ADDS, "dir;")].into_iter();
    let each = each.flat_map(|(verb, on)| [nemo(data, (verb, on), exec), script(data, verb, exec)]);
    dolphin.chain(each).collect()
}

fn service(data: &Path, (kind, mime, verbs): (&str, &str, &[Verb]), exec: &str) -> Entry {
    let place = data.join(format!("kio/servicemenus/hash-gordon-{kind}.desktop"));
    let named: String = verbs.iter().map(|(verb, _)| [verb, ";"].concat()).collect();
    let head = format!(
        "[Desktop Entry]\nType=Service\nMimeType={mime};\nActions={named}\n\
            X-KDE-Submenu=Hash Gordon\n"
    );
    let each = verbs.iter().map(|verb| action(*verb, exec));
    Entry { place, text: std::iter::once(head).chain(each).collect(), runs: true }
}

fn action((verb, label): Verb, exec: &str) -> String {
    format!("\n[Desktop Action {verb}]\nName={label}\nIcon=hash-gordon\nExec={exec} {verb} -- %F\n")
}

fn nemo(data: &Path, ((verb, label), on): (Verb, &str), exec: &str) -> Entry {
    let place = data.join(format!("nemo/actions/hash-gordon-{verb}.nemo_action"));
    let text = format!(
        "[Nemo Action]\nName=Hash Gordon: {label}\nIcon-Name=hash-gordon\n\
            Exec={exec} {verb} -- %F\nSelection=notnone\nExtensions={on}\n"
    );
    Entry { place, text, runs: false }
}

// WHY: Nautilus shows a folder of scripts as a submenu, with no add-on to install
fn script(data: &Path, (verb, label): Verb, exec: &str) -> Entry {
    let place = data.join("nautilus/scripts/Hash Gordon").join(label);
    let quoted = exec.trim_matches('"').replace('\'', r"'\''");
    let text = format!("#!/bin/sh\nexec '{quoted}' {verb} -- \"$@\"\n");
    Entry { place, text, runs: true }
}

fn actions(exec: &str) -> String {
    let exec = exec.replace('"', "\\\"");
    let each = [(SCANS, "Any"), (ADDS, "Folders")].map(|((verb, label), selection)| {
        format!(
            "    (name: \"Hash Gordon: {label}\", selection: {selection}, \
            steps: [\"{exec} {verb} -- %F\"]),\n"
        )
    });
    format!("{OURS}[\n{}]\n", each.concat())
}

fn placed(entry: &Entry, change: Change) -> io::Result<()> {
    match change {
        Change::Install => written(entry),
        Change::Remove => removed(&entry.place),
    }
}

fn written(entry: &Entry) -> io::Result<()> {
    if let Some(folder) = entry.place.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(&entry.place, &entry.text)?;
    if entry.runs { runnable(&entry.place) } else { Ok(()) }
}

// WHY: Nautilus and Plasma offer only an entry that may be run
#[cfg(unix)]
fn runnable(place: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(place, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn runnable(place: &Path) -> io::Result<()> {
    fs::metadata(place).map(drop)
}

fn removed(place: &Path) -> io::Result<()> {
    gone(place)?;
    // WHY: only the folder made for the scripts is ours, and it goes only once it is empty
    if let Some(folder) = place.parent().filter(|folder| folder.ends_with("Hash Gordon")) {
        drop(fs::remove_dir(folder));
    }
    Ok(())
}
