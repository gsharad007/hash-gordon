use std::ffi::OsString;
use std::path::{Path, absolute};

use crate::watch_args::Watching;
use crate::{Outside, Report, entry, registry, watch};

pub(crate) fn command(wanted: &Watching, outside: &Outside<'_>) -> Result<Vec<String>, String> {
    let mut words = vec![text(outside.program)?];
    words.extend(folder_words(wanted, outside)?);
    words.extend(paths(wanted)?);
    words.extend(wanted.online.then(|| "--online".to_owned()));
    words.extend(times(wanted));
    Ok(words)
}

fn folder_words(wanted: &Watching, outside: &Outside<'_>) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    for folder in watch::folders(wanted, outside.env)? {
        words.extend(["--folder".to_owned(), text(&folder)?]);
    }
    Ok(words)
}

fn paths(wanted: &Watching) -> Result<Vec<String>, String> {
    let given = [("--history", &wanted.history), ("--key", &wanted.key)];
    let mut words = Vec::new();
    for (option, path) in given {
        let Some(path) = path else { continue };
        let whole = absolute(path).map_err(|error| error.to_string())?;
        words.extend([option.to_owned(), text(&whole)?]);
    }
    Ok(words)
}

fn times(wanted: &Watching) -> [String; 4] {
    let (interval, settle) = (wanted.interval.to_string(), wanted.settle.to_string());
    ["--interval".to_owned(), interval, "--settle".to_owned(), settle]
}

fn text(path: &Path) -> Result<String, String> {
    let text = path.to_str().map(str::to_owned);
    text.ok_or_else(|| format!("{}: not text", path.display()))
}

pub(crate) fn on(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, String> {
    let words = command(wanted, outside)?;
    let place = if cfg!(windows) {
        registry::enable(Path::new("reg"), &words)?
    } else {
        entry::enable(&words, outside.env)?
    };
    let text = format!("watching starts at your next login: {place}\n");
    Ok(Report { code: 0, text })
}

pub(crate) fn off(env: &dyn Fn(&str) -> Option<OsString>) -> Result<Report, String> {
    let place =
        if cfg!(windows) { registry::disable(Path::new("reg"))? } else { entry::disable(env)? };
    let text = format!("watching no longer starts at login: {place}\n");
    Ok(Report { code: 0, text })
}
