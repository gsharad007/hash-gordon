use std::ffi::OsString;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;

use super::desk::put;
use super::watching::downloads;
use crate::Desk;

fn opened(args: &[&str]) -> Desk {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    Desk::open(&args, std::path::Path::new("/opt/tray")).expect("open")
}

fn ask(page: &str, request: &str) -> String {
    let (host, _) =
        page.strip_prefix("http://").and_then(|rest| rest.split_once('/')).expect("url");
    let mut stream = TcpStream::connect(host).expect("connected");
    stream.write_all(request.as_bytes()).expect("asked");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    said
}

fn request(page: &str, method: &str, body: &str) -> String {
    let (host, secret) =
        page.strip_prefix("http://").and_then(|rest| rest.split_once('/')).expect("url");
    let length = body.len();
    format!("{method} /{secret} HTTP/1.1\r\nHost: {host}\r\nContent-Length: {length}\r\n\r\n{body}")
}

#[test]
fn the_settings_page_is_served_to_those_with_the_secret() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    let desk = opened(&["--history", &history]);
    let secret = desk.page.rsplit('/').next().expect("a secret");
    assert_eq!(secret.len(), 32, "{secret}");
    let shown = ask(&desk.page, &request(&desk.page, "GET", ""));
    assert!(shown.starts_with("HTTP/1.1 200 OK\r\n") && shown.contains("<form"), "{shown}");
    assert!(shown.contains("frame-ancestors 'none'") && shown.contains("no-store"), "{shown}");
    let guessed = request(&desk.page, "GET", "").replace(secret, "guess");
    assert!(ask(&desk.page, &guessed).starts_with("HTTP/1.1 403"), "no secret");
}

#[test]
fn a_tray_with_a_wrong_option_does_not_open() {
    let bad: Vec<OsString> = vec!["--frob".into()];
    assert!(Desk::open(&bad, std::path::Path::new("t")).is_err(), "unknown option");
}

#[test]
fn the_page_lists_what_is_watched_and_what_was_found() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    let chosen = folder.path("in");
    let args = ["--history", &history, "--folder", &chosen];
    let desk = opened(&args);
    put(&folder, "watch.tsv", "1\tFAILED\t-\t3\t1\t/d/old\n2\tMATCHES\t-\t3\t1\t/d/new\ncut");
    let shown = ask(&desk.page, &request(&desk.page, "GET", ""));
    assert!(shown.contains(&format!("<li>{chosen} &mdash; chosen</li>")), "{shown}");
    let newest = format!("{:<13}/d/new\n{:<13}/d/old</pre>", "MATCHES", "FAILED");
    assert!(shown.contains(&newest), "{shown}");
}

#[test]
fn a_folder_chosen_twice_is_listed_once() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    let chosen = folder.path("in");
    let desk = opened(&["--history", &history, "--folder", &chosen, "--folder", &chosen]);
    let shown = ask(&desk.page, &request(&desk.page, "GET", ""));
    assert_eq!(shown.matches("<li>").count(), 1, "{shown}");
}

#[test]
fn a_request_that_is_cut_off_is_still_answered() {
    let folder = downloads();
    let desk = opened(&["--history", &folder.path("history.tsv")]);
    let (host, _) = desk.page.trim_start_matches("http://").split_once('/').expect("url");
    let mut stream = TcpStream::connect(host).expect("connected");
    stream.write_all(b"GET").expect("asked");
    stream.shutdown(std::net::Shutdown::Write).expect("shut");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    assert!(said.starts_with("HTTP/1.1 403"), "{said}");
}

#[test]
fn a_log_that_cannot_be_read_is_said_on_the_page() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    std::fs::create_dir(folder.path("watch.tsv")).expect("in the way");
    let desk = opened(&["--history", &history]);
    let shown = ask(&desk.page, &request(&desk.page, "GET", ""));
    assert!(shown.contains("ERROR: ") && shown.contains("watch.tsv"), "{shown}");
}

#[test]
fn the_page_shows_an_odd_name_as_a_notification_would() {
    let folder = downloads();
    put(&folder, "watch.tsv", "1\tFAILED\t-\t3\t1\thex:2f642f610a62\n");
    let desk = opened(&["--history", &folder.path("history.tsv")]);
    let shown = ask(&desk.page, &request(&desk.page, "GET", ""));
    assert!(shown.contains("/d/a?b") && !shown.contains("hex:"), "{shown}");
}
