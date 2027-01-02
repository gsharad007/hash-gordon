use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

use cucumber::{given, then, when};

use super::Desk;
use super::watching::stubbed_path;

const ENTRIES: [&str; 7] = [
    "data/kio/servicemenus/hash-gordon-files.desktop",
    "data/kio/servicemenus/hash-gordon-folders.desktop",
    "data/nemo/actions/hash-gordon-scan.nemo_action",
    "data/nemo/actions/hash-gordon-add.nemo_action",
    "data/nautilus/scripts/Hash Gordon/Scan",
    "data/nautilus/scripts/Hash Gordon/Add folder to watched list",
    "config/cosmic/com.system76.CosmicFiles/v1/context_actions",
];

fn hash_gordon(desk: &mut Desk, args: &[&str]) -> io::Result<()> {
    desk.lay_out()?;
    let home = desk.folder.path();
    let done = Command::new(env!("CARGO_BIN_EXE_hash-gordon"))
        .current_dir(home)
        .env("PATH", stubbed_path()?)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("XDG_DOWNLOAD_DIR")
        .args(args)
        .output()?;
    desk.code = done.status.code();
    desk.said = String::from_utf8_lossy(&done.stderr).into_owned();
    Ok(())
}

fn asked(desk: &mut Desk, command: &str, target: &str) -> io::Result<()> {
    let settings = desk.folder.path().join("settings.json");
    if !settings.exists() {
        // WHY: online checking is on unless turned off, and a scenario must not call real servers
        fs::write(settings, "{\"online\":false}")?;
    }
    hash_gordon(desk, &[command, "--history", "history.tsv", "--", target])?;
    assert_ne!(desk.code, Some(3), "{}", desk.said);
    Ok(())
}

#[when(expr = "{word} is scanned from the menu")]
fn file_scanned(desk: &mut Desk, name: String) -> io::Result<()> {
    asked(desk, "scan", &["downloads", &name.into_boxed_str()].join("/"))
}

#[when("the folder is scanned from the menu")]
fn folder_scanned(desk: &mut Desk) -> io::Result<()> {
    asked(desk, "scan", "downloads")
}

#[given(expr = "a folder {word} to watch")]
fn a_folder(desk: &mut Desk, name: String) -> io::Result<()> {
    desk.output = name;
    fs::create_dir_all(desk.folder.path().join("Downloads"))?;
    fs::create_dir_all(desk.folder.path().join(&desk.output))
}

#[when(expr = "{word} is added to the watched folders from the menu")]
fn added(desk: &mut Desk, name: String) -> io::Result<()> {
    asked(desk, "add", &name.into_boxed_str())
}

#[then(expr = "the watched folders are Downloads and {word}")]
fn watched(desk: &mut Desk, name: String) {
    desk.output = fs::read_to_string(desk.folder.path().join("settings.json")).unwrap_or_default();
    let settings = hash_gordon_core::Settings::parse(&desk.output).unwrap_or_default();
    let folders: Vec<_> = settings.folders.iter().map(PathBuf::from).collect();
    let found: Vec<_> = folders.iter().filter_map(|one| one.file_name()?.to_str()).collect();
    assert_eq!(found, ["Downloads", &name.into_boxed_str()], "{}", desk.output);
}

#[then(expr = "the desktop is told the answer {word} for {word}")]
fn answered(desk: &mut Desk, word: String, name: String) {
    desk.output = fs::read_to_string(desk.folder.path().join("alerts")).unwrap_or_default();
    let (word, name) = (word.into_boxed_str(), name.into_boxed_str());
    let both = desk.output.contains(&*word) && desk.output.contains(&*name);
    assert!(both || cfg!(not(unix)), "{}", desk.output);
}

#[when("the right-click menu is installed")]
fn installed(desk: &mut Desk) -> io::Result<()> {
    if cfg!(unix) {
        fs::create_dir_all(desk.folder.path().join("config/cosmic"))?;
        hash_gordon(desk, &["menu", "install"])?;
        assert_eq!(desk.code, Some(0), "{}", desk.said);
    }
    Ok(())
}

#[when("the right-click menu is removed")]
fn removed(desk: &mut Desk) -> io::Result<()> {
    if cfg!(unix) {
        hash_gordon(desk, &["menu", "remove"])?;
        assert_eq!(desk.code, Some(0), "{}", desk.said);
    }
    Ok(())
}

#[then("every file manager can scan and add")]
fn offered(desk: &mut Desk) {
    if cfg!(unix) {
        let texts = ENTRIES.map(|one| fs::read_to_string(desk.folder.path().join(one)));
        assert!(texts.iter().all(Result::is_ok), "{texts:?}");
        desk.output = texts.into_iter().flatten().collect();
        let both = desk.output.contains(" scan -- ") && desk.output.contains(" add -- ");
        assert!(both, "{}", desk.output);
    }
}

#[then("no menu entry is left")]
fn gone(desk: &mut Desk) {
    let left = ENTRIES.iter().filter(|one| desk.folder.path().join(one).exists());
    desk.output = left.copied().collect();
    assert_eq!(desk.output, "", "left behind");
}
