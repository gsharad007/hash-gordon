use std::path::Path;

use hash_gordon_core::run_value;

use super::ADD;
use crate::autostart::text;
use crate::{Change, Error, registry};

type Verb = (&'static str, &'static str, &'static str);

const FILES: &str = r"HKCU\Software\Classes\*\shell\HashGordon";
const FOLDERS: &str = r"HKCU\Software\Classes\Directory\shell\HashGordon";
const BOTH: [Verb; 2] = [("01scan", "Scan", "scan"), ("02add", ADD, "add")];
const MENUS: [(&str, &[Verb]); 2] = [(FILES, BOTH.split_at(1).0), (FOLDERS, &BOTH)];

pub(super) fn changed((reg, program): (&Path, &Path), change: Change) -> Result<String, Error> {
    for (key, _) in MENUS {
        dropped(reg, key)?;
    }
    if change == Change::Install {
        set(reg, &text(program)?)?;
    }
    Ok("the right-click menu of Explorer is set\n".to_owned())
}

// WHY: one that is not there needs no removing, and starting afresh drops old entries
fn dropped(reg: &Path, key: &str) -> Result<(), Error> {
    if registry::ran(reg, &["query", key]).is_ok() {
        registry::ran(reg, &["delete", key, "/f"])?;
    }
    Ok(())
}

fn set(reg: &Path, program: &str) -> Result<(), Error> {
    for args in added(program)? {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        registry::ran(reg, &args)?;
    }
    Ok(())
}

fn value(key: &str, name: &str, data: &str) -> Vec<String> {
    let name: &[&str] = if name.is_empty() { &["/ve"] } else { &["/v", name] };
    let words = [&["add", key], name, &["/d", data, "/f"]].concat();
    words.into_iter().map(str::to_owned).collect()
}

pub(super) fn added(program: &str) -> Result<Vec<Vec<String>>, Error> {
    let quoted = run_value(&[program.to_owned()]).ok_or(Error::Unquotable)?;
    let menus = MENUS.iter().flat_map(|menu| submenu(menu, (program, &quoted)));
    Ok(menus.collect())
}

fn submenu((key, verbs): &(&str, &[Verb]), (program, quoted): (&str, &str)) -> Vec<Vec<String>> {
    // WHY: an empty SubCommands has Explorer take the entries from the shell key below
    let named = [("MUIVerb", "Hash Gordon"), ("Icon", program), ("SubCommands", "")];
    let head = named.into_iter().map(|(name, data)| value(key, name, data));
    head.chain(verbs.iter().flat_map(|verb| entry(key, verb, quoted))).collect()
}

fn entry(key: &str, (id, label, verb): &Verb, quoted: &str) -> [Vec<String>; 2] {
    let entry = format!(r"{key}\shell\{id}");
    let command = format!("{quoted} {verb} -- \"%1\"");
    [value(&entry, "MUIVerb", label), value(&format!(r"{entry}\command"), "", &command)]
}
