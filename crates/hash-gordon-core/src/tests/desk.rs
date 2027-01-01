use proptest::prelude::*;

use crate::{
    Answer, Format, Head, KNOWN_FOLDERS, Message, Platform, Records, Settings, Submitted, Then,
    escaped, native_manifest,
};

pub(super) fn chosen() -> Settings {
    Settings {
        folders: vec!["/a".to_owned(), "/b \"c\"".to_owned()],
        detect: true,
        online: false,
        paused: true,
        key: Some("/k.pub".to_owned()),
        interval: 9,
        settle: 0,
        depth: 3,
        then: Then { record: Records { keep: false, hide: false }, scan: true, passes: false },
    }
}

#[test]
fn settings_read_back_and_start_with_online_checks_on() {
    assert_eq!(Settings::parse(&chosen().to_text()), Some(chosen()), "reads back");
    assert_eq!(Settings::parse("{}"), Some(Settings::default()), "empty");
    let plain = Settings::default();
    assert!(plain.online, "asking the sources is what the app is for");
    assert!(!plain.detect && !plain.paused, "nothing else on unasked");
    assert_eq!((plain.interval, plain.settle), (5, 30), "times");
    assert_eq!(Settings::parse(&plain.to_text()), Some(plain), "no key reads back");
}

#[test]
fn settings_that_are_not_understood_are_refused() {
    let bad = [
        "",
        "[]",
        r#"{"onlin":true}"#,
        r#"{"online":1}"#,
        r#"{"interval":0}"#,
        r#"{"settle":-1}"#,
        r#"{"folders":[1]}"#,
        r#"{"folders":"a"}"#,
        r#"{"key":2}"#,
    ];
    for text in bad {
        assert_eq!(Settings::parse(text), None, "{text}");
    }
}

fn found(format: Format, text: &str) -> Vec<String> {
    format.folders(text, "/home/me")
}

#[test]
fn each_format_names_its_folder() {
    let dirs = "# c\nXDG_DOWNLOAD_DIR=\"$HOME/Incoming\"\nXDG_MUSIC_DIR=\"$HOME/m\"\n";
    assert_eq!(found(Format::UserDirs, dirs), ["/home/me/Incoming"]);
    let prefs = "user_pref(\"browser.download.dir\", \"/data/dl\");\nuser_pref(\"x\", 1);";
    assert_eq!(found(Format::Mozilla, prefs), ["/data/dl"]);
    let windows = r#"user_pref("browser.download.dir", "D:\\Incoming");"#;
    assert_eq!(found(Format::Mozilla, windows), ["D:\\Incoming"]);
    let chromium = r#"{"download":{"default_directory":"/srv/c/"}}"#;
    assert_eq!(found(Format::Chromium, chromium), ["/srv/c"]);
    assert_eq!(found(Format::Transmission, r#"{"download-dir":"/srv/t"}"#), ["/srv/t"]);
    let bittorrent =
        "[BitTorrent]\nSession\\DefaultSavePath=/srv/q\nDownloads\\SavePath=/srv/old\n";
    assert_eq!(found(Format::QBittorrent, bittorrent), ["/srv/q", "/srv/old"]);
    assert_eq!(found(Format::Aria2, "max=1\n dir=/srv/a \n"), ["/srv/a"]);
}

#[test]
fn unusable_folders_are_left_out() {
    for bad in ["relative", "/", "/home/me", "/home/me/", "C:\\", "/ab", ""] {
        assert_eq!(found(Format::Aria2, &format!("dir={bad}")), Vec::<String>::new(), "{bad}");
    }
    assert_eq!(found(Format::Chromium, "{"), Vec::<String>::new(), "damaged");
    assert_eq!(found(Format::Mozilla, "user_pref(\"browser.download.dir\", 3);"), [""; 0]);
}

#[test]
fn both_systems_know_the_browsers_and_their_files_fit_their_formats() {
    for platform in [Platform::Linux, Platform::Windows] {
        let apps = platform.apps();
        for name in ["LibreWolf", "Firefox", "Chrome", "qBittorrent", "Transmission"] {
            assert!(apps.iter().any(|app| app.name == name), "{name} on {platform:?}");
        }
        for app in apps {
            let (file, nested) = match app.format {
                Format::Mozilla => ("prefs.js", true),
                Format::Chromium => ("Preferences", true),
                Format::UserDirs => ("user-dirs.dirs", false),
                Format::Transmission => ("settings.json", false),
                Format::Aria2 => ("aria2.conf", false),
                Format::QBittorrent if platform == Platform::Windows => ("qBittorrent.ini", false),
                Format::QBittorrent => ("qBittorrent.conf", false),
            };
            assert_eq!((app.file, app.nested), (file, nested), "{}", app.name);
        }
    }
    assert!(KNOWN_FOLDERS.iter().all(|(_, folder)| folder.starts_with("Downloads/")));
}

#[test]
fn the_manifest_lets_only_the_extension_start_the_helper() {
    let manifest = native_manifest("/h/host");
    for part in [r#""name": "hash_gordon""#, r#""path": "/h/host""#, r#""type": "stdio""#] {
        assert!(manifest.contains(part), "{part} in {manifest}");
    }
    assert!(manifest.contains("hash-gordon@hash-gordon") && manifest.ends_with("}\n"));
}

#[test]
fn browser_messages_are_read_and_answered() {
    let verify = br#"{"type":"verify","file":"/d/a","url":"https://x.org/a"}"#;
    let url = Some("https://x.org/a".to_owned());
    assert_eq!(
        Message::parse(verify),
        Some(Message::Verify { file: "/d/a".to_owned(), url, expect: None })
    );
    let plain = br#"{"type":"verify","file":"/d/a","url":"http://x.org/a"}"#;
    let expected = Message::Verify { file: "/d/a".to_owned(), url: None, expect: None };
    assert_eq!(Message::parse(plain), Some(expected), "plain http is not asked");
    assert_eq!(Message::parse(br#"{"type":"status"}"#), Some(Message::Status));
    for bad in [&b"{"[..], b"{}", br#"{"type":"verify"}"#, br#"{"type":"run","file":"x"}"#] {
        assert_eq!(Message::parse(bad), None, "{bad:?}");
    }
    let answer = Answer {
        file: "a".to_owned(),
        word: "FAILED".to_owned(),
        reason: "why".to_owned(),
        sha256: "00".to_owned(),
        sources: vec!["s: DIFFERS".to_owned()],
        alarm: true,
    };
    let json = answer.to_json();
    for part in [r#""word":"FAILED""#, r#""alarm":true"#, r#""sources":["s: DIFFERS"]"#] {
        assert!(json.contains(part), "{part} in {json}");
    }
}

#[test]
fn qbittorrent_on_windows_is_read_from_its_ini_with_its_slashes() {
    let apps = Platform::Windows.apps();
    let app = apps.iter().find(|app| app.name == "qBittorrent").expect("listed");
    assert_eq!(app.file, "qBittorrent.ini");
    let text = "Session\\DefaultSavePath=C:/Users/me/Seeds/\nDownloads\\SavePath=D:\\Kept";
    let found = app.format.folders(text, "C:\\Users\\me");
    assert!(found.contains(&"C:/Users/me/Seeds".to_owned()), "{found:?}");
}

#[cfg(not(miri))]
proptest! {
    #[test]
    fn escaped_text_holds_no_markup(text in ".*") {
        let safe = escaped(&text);
        prop_assert!(!safe.contains(['<', '>', '"', '\'']));
    }

    #[test]
    fn any_settings_read_back(folders in proptest::collection::vec(".*", 0..3), settle: u64) {
        let settings = Settings { folders, settle, ..Settings::default() };
        prop_assert_eq!(Settings::parse(&settings.to_text()), Some(settings));
    }

    #[test]
    fn no_input_panics(text in ".*") {
        let (_, _, _) = (Settings::parse(&text), Submitted::read(&text), Head::read(&text));
        let (_, _) = (Message::parse(text.as_bytes()), Format::Mozilla.folders(&text, &text));
    }
}

#[test]
fn a_pasted_sha256_comes_with_the_request() {
    let sum = "a".repeat(64);
    let asked = |text: &str| {
        let message = format!("{{\"type\":\"verify\",\"file\":\"/d/a\",\"expect\":\"{text}\"}}");
        match Message::parse(message.as_bytes()) {
            Some(Message::Verify { expect, .. }) => expect,
            _ => None,
        }
    };
    assert_eq!(asked(&sum), Some(sum.clone()));
    assert_eq!(asked("short"), None);
}
