#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;

use super::explorer::added;
#[cfg(unix)]
use super::explorer::changed as windows;
#[cfg(unix)]
use super::linux::{OURS, changed as linux};
#[cfg(unix)]
use crate::Change;

#[cfg(unix)]
fn installed(home: &Path, change: Change) -> String {
    let env = |name: &str| (name == "HOME").then(|| OsString::from(home));
    linux((&env, Path::new("/opt/hg/tray")), change).expect("done")
}

#[test]
fn each_explorer_menu_is_a_submenu_that_quotes_the_program_and_the_file() {
    let all = added(r"C:\Hash Gordon\tray.exe").expect("quotable");
    let lines: Vec<String> = all.iter().map(|words| words.join("|")).collect();
    let text = lines.join("\n");
    assert!(text.contains("|SubCommands|/d||/f"), "{text}");
    assert!(text.contains(r#""C:\Hash Gordon\tray.exe" scan -- "%1"|/f"#), "{text}");
    assert_eq!(text.matches(r"shell\02add\command").count(), 1, "folders only: {text}");
    assert!(added("a\"b").is_err(), "unquotable");
}

#[test]
#[cfg(unix)]
fn reg_is_asked_to_add_and_to_remove() {
    let tray = Path::new("/opt/hg/tray");
    for change in [Change::Install, Change::Remove] {
        windows((Path::new("/bin/true"), tray), change).expect("done");
    }
    assert!(windows((Path::new("/bin/false"), tray), Change::Install).is_err(), "refused");
    windows((Path::new("/bin/false"), tray), Change::Remove).expect("nothing there");
}

#[test]
#[cfg(unix)]
fn cosmic_actions_of_the_users_own_are_left_alone() {
    let home = tempfile::tempdir().expect("a folder");
    let folder = home.path().join(".config/cosmic/com.system76.CosmicFiles/v1");
    fs::create_dir_all(&folder).expect("made");
    let place = folder.join("context_actions");
    fs::write(&place, "[]\n").expect("written");
    let said = installed(home.path(), Change::Install);
    assert!(said.contains("left alone"), "{said}");
    installed(home.path(), Change::Remove);
    assert_eq!(fs::read_to_string(&place).expect("kept"), "[]\n");
    fs::remove_file(&place).expect("gone");
    installed(home.path(), Change::Install);
    let written = fs::read_to_string(&place).expect("written");
    assert!(written.starts_with(OURS), "{written}");
    assert!(written.contains(r#"steps: ["\"/opt/hg/tray\" scan -- %F"]"#), "{written}");
}

#[test]
#[cfg(unix)]
fn scripts_can_be_run_and_their_folder_goes_with_them() {
    use std::os::unix::fs::PermissionsExt as _;

    let home = tempfile::tempdir().expect("a folder");
    let scripts = home.path().join(".local/share/nautilus/scripts/Hash Gordon");
    installed(home.path(), Change::Install);
    let mode = fs::metadata(scripts.join("Scan")).expect("there").permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "runs");
    installed(home.path(), Change::Remove);
    assert!(!scripts.exists(), "gone");
}
