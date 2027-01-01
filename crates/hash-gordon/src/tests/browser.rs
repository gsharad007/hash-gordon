#[cfg(unix)]
use std::ffi::OsString;
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;
use std::sync::Mutex;

use super::Desk as Folder;
#[cfg(unix)]
use super::desk::command;
#[cfg(unix)]
use super::desk::made;
use super::desk::{env, put, quoted};
use super::watching::{downloads, still};
use crate::{Outside, converse};

fn message(json: &str) -> Vec<u8> {
    let length = u32::try_from(json.len()).expect("short").to_ne_bytes();
    [&length[..], json.as_bytes()].concat()
}

fn talk(folder: &Folder, input: &[u8]) -> Vec<String> {
    let env = env(folder);
    let outside = still(&env);
    let mut output = Vec::new();
    converse(&mut &input[..], &mut output, &outside).expect("talked");
    let mut answers = Vec::new();
    let mut rest = &output[..];
    while let Some((length, after)) = rest.split_first_chunk::<4>() {
        let length = usize::try_from(u32::from_ne_bytes(*length)).expect("fits");
        let (one, after) = after.split_at(length);
        answers.push(String::from_utf8(one.to_vec()).expect("text"));
        rest = after;
    }
    answers
}

#[test]
fn the_browser_is_answered_message_by_message() {
    let folder = downloads();
    let file = quoted(&folder.path("in/app"));
    let verify = format!("{{\"type\":\"verify\",\"file\":\"{file}\"}}");
    let input = [message("{\"type\":\"status\"}"), message(&verify), message("{}")].concat();
    let answers = talk(&folder, &input);
    assert_eq!(answers.len(), 3, "{answers:?}");
    assert!(answers[0].contains("\"word\":\"READY\""), "{}", answers[0]);
    assert!(answers[1].contains("\"word\":\"UNVERIFIED\"") && answers[1].contains("ba7816bf"));
    assert!(answers[1].contains("\"alarm\":false"), "{}", answers[1]);
    assert!(answers[2].contains("not understood"), "{}", answers[2]);
    let log = fs::read_to_string(folder.path("data/hash-gordon/watch.tsv")).expect("logged");
    let entry = log.lines().next().expect("one");
    assert!(entry.contains("\tUNVERIFIED\tba7816bf") && entry.ends_with("app"), "{log}");
    let missing = talk(&folder, &message("{\"type\":\"verify\",\"file\":\"/nonexistent\"}"));
    assert!(missing[0].contains("\"alarm\":true") && missing[0].contains("ERROR"), "{missing:?}");
}

#[test]
fn bytes_a_pasted_sha256_rejects_are_not_remembered() {
    let folder = downloads();
    let ask = |expect: &str| {
        let file = quoted(&folder.path("in/app"));
        let asked = format!("{{\"type\":\"verify\",\"file\":\"{file}\"{expect}}}");
        talk(&folder, &message(&asked)).remove(0)
    };
    ask("");
    let wrong = format!(",\"expect\":\"{}\"", "0".repeat(64));
    assert!(ask(&wrong).contains("FAILED"));
    fs::write(folder.path("in/app"), "the right bytes").expect("written");
    let right = ask("");
    assert!(right.contains("\"word\":\"UNVERIFIED\""), "not held against the rest: {right}");
    let sum = right.split("\"sha256\":\"").nth(1).and_then(|rest| rest.get(..64)).expect("a hash");
    assert!(ask(&format!(",\"expect\":\"{sum}\"")).contains("MATCHES"));
    fs::write(folder.path("in/app"), "other bytes").expect("written");
    assert!(ask("").contains("FAILED"), "what a pasted SHA-256 confirmed stays remembered");
}

// WHY: twenty million bytes are too slow to read under Miri
#[cfg(not(miri))]
#[test]
fn the_log_is_kept_small_when_only_the_browser_writes_it() {
    let folder = downloads();
    let line = "1\tUNVERIFIED\t-\t1\t1\tsame\n";
    put(&folder, "data/hash-gordon/watch.tsv", &line.repeat(800_000));
    let file = quoted(&folder.path("in/app"));
    talk(&folder, &message(&format!("{{\"type\":\"verify\",\"file\":\"{file}\"}}")));
    let log = fs::metadata(folder.path("data/hash-gordon/watch.tsv")).expect("logged");
    assert!(log.len() < 1 << 20, "{}", log.len());
}

#[test]
fn an_oversized_or_cut_off_message_ends_the_talk() {
    let folder = Folder::new();
    let huge = [&(1_u32 << 20).to_ne_bytes()[..], b"{}"].concat();
    assert_eq!(talk(&folder, &huge), Vec::<String>::new(), "too long");
    assert_eq!(talk(&folder, &[1, 0]), Vec::<String>::new(), "no length");
    let largest = 64_usize << 10;
    let padded = [" ".repeat(largest - 17), "{\"type\":\"status\"}".to_owned()].concat();
    assert_eq!(talk(&folder, &message(&padded)).len(), 1, "the largest allowed");
}

#[test]
fn an_online_setting_sends_the_address_the_download_came_from() {
    let folder = downloads();
    put(&folder, "data/hash-gordon/settings.json", "{\"online\":true}");
    let asked = Mutex::new(Vec::new());
    let file = quoted(&folder.path("in/app"));
    let url = "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz";
    let text = format!("{{\"type\":\"verify\",\"file\":\"{file}\",\"url\":\"{url}\"}}");
    let fetch = |address: &str| {
        asked.lock().expect("noted").push(address.to_owned());
        Ok(None)
    };
    let env = env(&folder);
    let outside = Outside { fetch: &fetch, ..still(&env) };
    converse(&mut &message(&text)[..], &mut Vec::new(), &outside).expect("talked");
    let asked = asked.lock().expect("read").join(" ");
    assert!(asked.contains("circl") && asked.contains("left-pad"), "{asked}");
}

#[cfg(unix)]
#[test]
fn the_browser_helper_is_registered_and_removed() {
    let folder = Folder::new();
    assert_eq!(command(&folder, &["browser", "paint"]).code, 3, "unknown");
    let missing = command(&folder, &["browser", "install"]);
    assert!(missing.code == 3 && missing.text.contains("not there"), "{}", missing.text);
    put(&folder, "bin/hash-gordon-host", "");
    let program = PathBuf::from(folder.path("bin/hash-gordon-tray"));
    let env = env(&folder);
    let outside = Outside { program: &program, ..still(&env) };
    let args: Vec<OsString> = ["browser", "install"].iter().map(OsString::from).collect();
    assert_eq!(crate::run(&args, &outside).code, 0, "installed");
    let places = [".librewolf", ".mozilla"].map(|browser| {
        folder.path(&format!("home/{browser}/native-messaging-hosts/hash_gordon.json"))
    });
    for place in &places {
        let manifest = fs::read_to_string(place).expect("written");
        assert!(manifest.contains("hash-gordon-host"), "{manifest}");
    }
    assert_eq!(command(&folder, &["browser", "remove"]).code, 0, "removed");
    assert!(places.iter().all(|place| !PathBuf::from(place).exists()), "gone");
    assert_eq!(command(&folder, &["browser", "remove"]).code, 0, "twice");
    made(&folder, "home/.librewolf/native-messaging-hosts/hash_gordon.json/kept");
    assert_eq!(command(&folder, &["browser", "remove"]).code, 3, "cannot");
    assert_eq!(command(&folder, &["detect", "all"]).code, 3, "unknown");
}

#[test]
fn a_key_in_the_settings_verifies_what_is_signed_and_passes_the_rest() {
    let folder = downloads();
    let key = quoted(&super::fixture("publisher.pub"));
    put(&folder, "data/hash-gordon/settings.json", &format!("{{\"key\":\"{key}\"}}"));
    put(&folder, "in/signed", "gordon");
    fs::copy(super::fixture("gordon.minisig"), folder.path("in/signed.minisig")).expect("copied");
    let ask = |name| {
        let file = quoted(&folder.path(name));
        talk(&folder, &message(&format!("{{\"type\":\"verify\",\"file\":\"{file}\"}}"))).concat()
    };
    assert!(ask("in/signed").contains("\"word\":\"VERIFIED\""), "{}", ask("in/signed"));
    assert!(ask("in/app").contains("\"word\":\"UNVERIFIED\""), "{}", ask("in/app"));
}

#[test]
fn a_pasted_sha256_is_checked_against_the_file() {
    let folder = downloads();
    let file = quoted(&folder.path("in/app"));
    let word = |sum: &str| {
        let verify = format!("{{\"type\":\"verify\",\"file\":\"{file}\",\"expect\":\"{sum}\"}}");
        talk(&folder, &message(&verify)).remove(0)
    };
    let right = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert!(word(right).contains("\"word\":\"MATCHES\""), "{}", word(right));
    assert!(word(&"0".repeat(64)).contains("\"word\":\"FAILED\""));
}
