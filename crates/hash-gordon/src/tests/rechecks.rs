use std::fs;

use super::records::watched;
use super::watching::downloads;
use crate::Scan;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn a_list_that_says_nothing_about_a_download_leaves_it_alone() {
    let desk = downloads();
    watched(&desk, &Scan::Absent);
    fs::write(desk.path("in/app.sha256"), format!("{ABC}  other\n")).expect("written");
    let text = watched(&desk, &Scan::Absent).report.text;
    assert!(text.ends_with("app.sha256\n") && text.lines().count() == 1, "{text}");
}

#[cfg(unix)]
#[test]
fn the_address_a_download_came_from_is_asked_about_when_online() {
    let desk = downloads();
    let address = "https://example.org/dl/app";
    xattr::set(desk.path("in/app"), "user.xdg.origin.url", address.as_bytes()).expect("marked");
    let asked = std::sync::Mutex::new(Vec::new());
    let fetch = |url: &str| {
        asked.lock().expect("unpoisoned").push(url.to_owned());
        Ok(None)
    };
    let (folder, history) = (desk.path("in"), desk.path("history.tsv"));
    let args = ["watch", "--folder", &folder, "--history", &history, "--settle", "0", "--once"];
    let args: Vec<_> = args.iter().chain(&["--online"]).map(Into::into).collect();
    super::watching::ran(&args, &|_| None, &fetch);
    let asked = asked.into_inner().expect("unpoisoned");
    assert!(asked.iter().any(|url| url.starts_with("https://example.org/dl/")), "{asked:?}");
}
