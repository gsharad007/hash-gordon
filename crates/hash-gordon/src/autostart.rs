use std::ffi::OsString;
use std::path::{Path, absolute};

use crate::watch_args::Watching;
use crate::{Outside, Report, entry, registry};

pub(crate) fn command(wanted: &Watching, outside: &Outside<'_>) -> Result<Vec<String>, String> {
    let mut words = vec![text(outside.program)?];
    words.extend(folder_words(wanted)?);
    words.extend(paths(wanted)?);
    words.extend(switches(wanted));
    words.extend(times(wanted));
    Ok(words)
}

fn switches(wanted: &Watching) -> impl Iterator<Item = String> {
    let given = [(wanted.online, "--online"), (wanted.detect, "--detect")];
    given.into_iter().filter(|(on, _)| *on).map(|(_, switch)| switch.to_owned())
}

fn folder_words(wanted: &Watching) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    for folder in &wanted.folders {
        words.extend(["--folder".to_owned(), whole(folder)?]);
    }
    Ok(words)
}

fn whole(folder: &Path) -> Result<String, String> {
    let missing = || format!("{}: no such folder", folder.display());
    let real = folder.is_dir().then_some(folder).ok_or_else(missing)?;
    text(&absolute(real).map_err(|error| error.to_string())?)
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

fn times(wanted: &Watching) -> Vec<String> {
    let (interval, settle) = (("--interval", wanted.interval), ("--settle", wanted.settle));
    let given = [interval, settle, ("--depth", wanted.depth)];
    let pair = |(option, time): (&str, Option<u64>)| {
        time.map(|time| [option.to_owned(), time.to_string()])
    };
    given.into_iter().filter_map(pair).flatten().collect()
}

fn text(path: &Path) -> Result<String, String> {
    let text = path.to_str().map(str::to_owned);
    text.ok_or_else(|| format!("{}: not text", path.display()))
}

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

pub(crate) fn enable(words: &[String], env: Env<'_>) -> Result<String, String> {
    if cfg!(windows) {
        registry::enable(Path::new("reg"), words)
    } else {
        entry::enable(words, env)
    }
}

pub(crate) fn disable(env: Env<'_>) -> Result<String, String> {
    if cfg!(windows) { registry::disable(Path::new("reg")) } else { entry::disable(env) }
}

pub(crate) fn enabled(env: Env<'_>) -> bool {
    if cfg!(windows) { registry::enabled(Path::new("reg")) } else { entry::enabled(env) }
}

pub(crate) fn on(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, String> {
    let place = enable(&command(wanted, outside)?, outside.env)?;
    let text = format!("watching starts at your next login: {place}\n");
    Ok(Report { code: 0, text })
}

pub(crate) fn off(env: Env<'_>) -> Result<Report, String> {
    let place = disable(env)?;
    let text = format!("watching no longer starts at login: {place}\n");
    Ok(Report { code: 0, text })
}
