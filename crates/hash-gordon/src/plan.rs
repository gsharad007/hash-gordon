use std::fs;
use std::path::{Path, PathBuf};

use hash_gordon_core::Settings;

use crate::Error;
use crate::autostart::text;
use crate::files;
use crate::watch_args::Watching;

pub(crate) fn settings_place(history: &Path) -> PathBuf {
    history.with_file_name("settings.json")
}

pub(crate) fn load(history: &Path) -> Result<Settings, Error> {
    let place = settings_place(history);
    let text = files::text_or_empty(&place)?;
    let text = if text.is_empty() { "{}" } else { &text };
    Settings::parse(text).ok_or(Error::DamagedSettings(place))
}

pub(crate) fn save(history: &Path, settings: &Settings) -> Result<(), Error> {
    let place = settings_place(history);
    let written = fs::create_dir_all(place.parent().unwrap_or(&place))
        .and_then(|()| files::replace(&place, &settings.to_text()));
    written.map_err(Error::at(&place))
}

pub(crate) fn planned(wanted: &Watching, history: &Path) -> Result<Settings, Error> {
    let mut settings = load(history)?;
    if !wanted.folders.is_empty() {
        let given = wanted.folders.iter().map(|folder| text(folder));
        settings.folders = given.collect::<Result<_, _>>()?;
    }
    overridden(wanted, settings)
}

fn overridden(wanted: &Watching, mut settings: Settings) -> Result<Settings, Error> {
    settings.detect |= wanted.detect;
    settings.online |= wanted.online;
    let key = wanted.key.as_deref().map(text).transpose()?;
    settings.key = key.or(settings.key);
    settings.interval = wanted.interval.unwrap_or(settings.interval);
    settings.settle = wanted.settle.unwrap_or(settings.settle);
    settings.depth = wanted.depth.unwrap_or(settings.depth);
    Ok(settings)
}
