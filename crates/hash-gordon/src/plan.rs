use std::fs;
use std::path::{Path, PathBuf};

use hash_gordon_core::Settings;

use crate::files;
use crate::watch_args::Watching;

pub(crate) fn settings_place(history: &Path) -> PathBuf {
    history.with_file_name("settings.json")
}

pub(crate) fn load(history: &Path) -> Result<Settings, String> {
    let place = settings_place(history);
    let text = files::text_or_empty(&place)?;
    let text = if text.is_empty() { "{}" } else { &text };
    let damaged = || format!("{}: the settings are not understood", place.display());
    Settings::parse(text).ok_or_else(damaged)
}

pub(crate) fn save(history: &Path, settings: &Settings) -> Result<(), String> {
    let place = settings_place(history);
    let written = fs::create_dir_all(place.parent().unwrap_or(&place))
        .and_then(|()| fs::write(&place, settings.to_text()));
    written.map_err(|error| format!("{}: {error}", place.display()))
}

pub(crate) fn planned(wanted: &Watching, history: &Path) -> Result<Settings, String> {
    let mut settings = load(history)?;
    if !wanted.folders.is_empty() {
        let given = wanted.folders.iter().map(|folder| folder.to_string_lossy().into_owned());
        settings.folders = given.collect();
    }
    Ok(overridden(wanted, settings))
}

fn overridden(wanted: &Watching, mut settings: Settings) -> Settings {
    settings.detect |= wanted.detect;
    settings.online |= wanted.online;
    let key = wanted.key.as_ref().map(|key| key.to_string_lossy().into_owned());
    settings.key = key.or(settings.key);
    settings.interval = wanted.interval.unwrap_or(settings.interval);
    settings.settle = wanted.settle.unwrap_or(settings.settle);
    settings.depth = wanted.depth.unwrap_or(settings.depth);
    settings
}
