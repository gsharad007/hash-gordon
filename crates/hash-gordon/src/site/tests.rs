use std::ffi::OsString;
use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use super::{Site, serve};
use crate::plan;
use crate::watch_args::Watching;

fn served(folder: &Path) -> (String, PathBuf) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bound");
    let host = listener.local_addr().expect("an address").to_string();
    let config = folder.join("config");
    let env = move |name: &str| (name == "XDG_CONFIG_HOME").then(|| OsString::from(&config));
    let history = folder.join("history.tsv");
    let site = Site {
        wanted: Watching::default(),
        history: history.clone(),
        program: PathBuf::from("/opt/tray"),
        env: Box::new(env),
        host: host.clone(),
        secret: "s".to_owned(),
    };
    thread::spawn(move || serve(&listener, &site));
    (host, history)
}

fn asked(host: &str, method: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(host).expect("connected");
    let length = body.len();
    let head = format!("{method} /s HTTP/1.1\r\nHost: {host}\r\nContent-Length: {length}");
    write!(stream, "{head}\r\n\r\n{body}").expect("asked");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    said
}

#[test]
fn a_saved_form_becomes_the_settings_and_the_startup_entry() {
    let folder = tempfile::tempdir().expect("a folder");
    let (host, history) = served(folder.path());
    let entry = folder.path().join("config/autostart/hash-gordon.desktop");
    let saved = asked(&host, "POST", "interval=9&settle=2&online=on&autostart=on");
    assert!(saved.contains(">Saved.<") && saved.contains("name=\"autostart\" checked"), "{saved}");
    let settings = plan::load(&history).expect("saved");
    assert_eq!((settings.interval, settings.settle, settings.online), (9, 2, true));
    let written = fs::read_to_string(&entry).expect("on");
    let words = format!("\"/opt/tray\" \"--history\" \"{}\"", history.display());
    assert!(written.contains(&words), "{written}");
    assert!(asked(&host, "POST", "interval=9").contains(">Saved.<"), "saved again");
    assert!(!entry.exists(), "off");
}

#[test]
fn a_form_that_is_not_understood_or_damaged_settings_are_said() {
    let folder = tempfile::tempdir().expect("a folder");
    let (host, history) = served(folder.path());
    assert!(asked(&host, "POST", "interval=0").contains(">Not saved.<"), "refused");
    fs::write(history.with_file_name("settings.json"), "junk").expect("written");
    assert!(asked(&host, "GET", "").contains("not understood"), "said");
}

#[test]
fn a_form_over_the_limit_is_refused_and_not_saved_cut_short() {
    let folder = tempfile::tempdir().expect("a folder");
    let (host, history) = served(folder.path());
    let mut stream = TcpStream::connect(&host).expect("connected");
    let head = format!("POST /s HTTP/1.1\r\nHost: {host}\r\nContent-Length: 70000");
    write!(stream, "{head}\r\n\r\n").expect("asked");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    assert!(said.contains(">Not saved.<"), "{said}");
    assert!(!history.with_file_name("settings.json").exists(), "nothing written");
}

#[test]
fn a_form_of_exactly_the_limit_is_saved() {
    let folder = tempfile::tempdir().expect("a folder");
    let (host, history) = served(folder.path());
    let body = format!("folders=/{}", "a".repeat((64 << 10) - 9));
    assert!(asked(&host, "POST", &body).contains(">Saved.<"), "whole");
    assert_eq!(plan::load(&history).expect("saved").folders.len(), 1);
}
