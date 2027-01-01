use std::fs;

use hash_gordon_core::Mark;

use super::written;

fn names(folder: &std::path::Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("listed").flatten();
    let mut names: Vec<String> =
        entries.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn a_new_record_takes_the_place_of_the_old_one() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("a.iso");
    written((&file, false), "one", Mark::Matched).expect("written");
    written((&file, false), "two", Mark::Failed).expect("written");
    assert_eq!(names(folder.path()), ["a.iso.hg-failed"]);
    let text = fs::read_to_string(folder.path().join("a.iso.hg-failed")).expect("read");
    assert_eq!(text, "two");
    assert!(
        written((&folder.path().join("gone/a"), false), "x", Mark::Failed).is_err(),
        "no folder"
    );
}

#[cfg(unix)]
#[test]
fn links_planted_where_a_record_goes_are_not_followed() {
    let folder = tempfile::tempdir().expect("a folder");
    let victim = folder.path().join("victim");
    fs::write(&victim, "kept").expect("written");
    for name in ["a.hg-matched", "a.hg-matched.part", "a.hg-verified"] {
        std::os::unix::fs::symlink(&victim, folder.path().join(name)).expect("linked");
    }
    written((&folder.path().join("a"), false), "record", Mark::Matched).expect("written");
    assert_eq!(fs::read_to_string(&victim).expect("read"), "kept");
    assert_eq!(names(folder.path()), ["a.hg-matched", "victim"]);
}
