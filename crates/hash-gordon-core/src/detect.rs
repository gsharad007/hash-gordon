use serde_json::Value;

#[doc = include_str!("../docs/api/format.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    #[doc = include_str!("../docs/api/format_user_dirs.md")]
    UserDirs,
    #[doc = include_str!("../docs/api/format_mozilla.md")]
    Mozilla,
    #[doc = include_str!("../docs/api/format_chromium.md")]
    Chromium,
    #[doc = include_str!("../docs/api/format_qbittorrent.md")]
    QBittorrent,
    #[doc = include_str!("../docs/api/format_transmission.md")]
    Transmission,
    #[doc = include_str!("../docs/api/format_aria2.md")]
    Aria2,
}

impl Format {
    #[doc = include_str!("../docs/api/format_folders.md")]
    #[must_use]
    pub fn folders(self, text: &str, home: &str) -> Vec<String> {
        let found = self.named(text, home).into_iter();
        found.filter_map(|path| usable(&path, home)).collect()
    }

    fn named(self, text: &str, home: &str) -> Vec<String> {
        match self {
            Self::UserDirs => user_dirs(text, home),
            Self::Mozilla => mozilla(text),
            Self::Chromium | Self::Transmission => json_at(text, &self.keys().concat()),
            _ => after(text, self.keys()),
        }
    }

    const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Chromium => &["/download/default_directory"],
            Self::Transmission => &["/download-dir"],
            Self::QBittorrent => &["Session\\DefaultSavePath=", "Downloads\\SavePath="],
            _ => &["dir="],
        }
    }
}

fn user_dirs(text: &str, home: &str) -> Vec<String> {
    let quoted = after(text, &["XDG_DOWNLOAD_DIR="]);
    let bare = quoted.iter().map(|value| value.trim_matches('"'));
    bare.map(|value| value.replacen("$HOME", home, 1)).collect()
}

fn mozilla(text: &str) -> Vec<String> {
    let values = after(text, &["user_pref(\"browser.download.dir\", "]);
    let read = |value: &String| serde_json::from_str(value.strip_suffix(");")?).ok();
    values.iter().filter_map(read).collect()
}

fn json_at(text: &str, pointer: &str) -> Vec<String> {
    let value: Option<Value> = serde_json::from_str(text).ok();
    let at = value.as_ref().and_then(|value| value.pointer(pointer));
    at.and_then(Value::as_str).map(str::to_owned).into_iter().collect()
}

fn after(text: &str, starts: &[&str]) -> Vec<String> {
    let lines = text.lines().map(str::trim);
    let values = lines.filter_map(|line| starts.iter().find_map(|start| line.strip_prefix(start)));
    values.map(str::to_owned).collect()
}

fn usable(path: &str, home: &str) -> Option<String> {
    let trimmed = path.trim_end_matches(['/', '\\']);
    let drive = matches!(trimmed.get(1..3), Some(":\\" | ":/"));
    let whole = trimmed.starts_with('/') || drive;
    let narrow = trimmed != home.trim_end_matches(['/', '\\']) && trimmed.len() > 3;
    (whole && narrow).then(|| trimmed.to_owned())
}

#[doc = include_str!("../docs/api/platform.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    #[doc = include_str!("../docs/api/platform_linux.md")]
    Linux,
    #[doc = include_str!("../docs/api/platform_windows.md")]
    Windows,
}

#[doc = include_str!("../docs/api/app.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    #[doc = include_str!("../docs/api/app_name.md")]
    pub name: &'static str,
    #[doc = include_str!("../docs/api/app_root.md")]
    pub root: &'static str,
    #[doc = include_str!("../docs/api/app_file.md")]
    pub file: &'static str,
    #[doc = include_str!("../docs/api/app_format.md")]
    pub format: Format,
    #[doc = include_str!("../docs/api/app_nested.md")]
    pub nested: bool,
}

const fn profiles(name: &'static str, root: &'static str, format: Format) -> App {
    let file = match format {
        Format::Mozilla => "prefs.js",
        _ => "Preferences",
    };
    App { name, root, file, format, nested: true }
}

const fn single(name: &'static str, root: &'static str, format: Format) -> App {
    let file = match format {
        Format::UserDirs => "user-dirs.dirs",
        Format::Transmission => "settings.json",
        Format::Aria2 => "aria2.conf",
        _ => "qBittorrent.conf",
    };
    App { name, root, file, format, nested: false }
}

const LINUX: [App; 14] = [
    single("Desktop", ".config", Format::UserDirs),
    profiles("LibreWolf", ".librewolf", Format::Mozilla),
    profiles("LibreWolf", ".var/app/io.gitlab.librewolf-community/.librewolf", Format::Mozilla),
    profiles("Firefox", ".mozilla/firefox", Format::Mozilla),
    profiles("Firefox", "snap/firefox/common/.mozilla/firefox", Format::Mozilla),
    profiles("Chrome", ".config/google-chrome", Format::Chromium),
    profiles("Chromium", ".config/chromium", Format::Chromium),
    profiles("Brave", ".config/BraveSoftware/Brave-Browser", Format::Chromium),
    profiles("Edge", ".config/microsoft-edge", Format::Chromium),
    profiles("Vivaldi", ".config/vivaldi", Format::Chromium),
    single("qBittorrent", ".config/qBittorrent", Format::QBittorrent),
    single("Transmission", ".config/transmission", Format::Transmission),
    single("Transmission", ".config/transmission-daemon", Format::Transmission),
    single("aria2", ".aria2", Format::Aria2),
];

const WINDOWS: [App; 9] = [
    profiles("LibreWolf", "AppData/Roaming/librewolf/Profiles", Format::Mozilla),
    profiles("Firefox", "AppData/Roaming/Mozilla/Firefox/Profiles", Format::Mozilla),
    profiles("Chrome", "AppData/Local/Google/Chrome/User Data", Format::Chromium),
    profiles("Chromium", "AppData/Local/Chromium/User Data", Format::Chromium),
    profiles("Brave", "AppData/Local/BraveSoftware/Brave-Browser/User Data", Format::Chromium),
    profiles("Edge", "AppData/Local/Microsoft/Edge/User Data", Format::Chromium),
    profiles("Vivaldi", "AppData/Local/Vivaldi/User Data", Format::Chromium),
    App {
        file: "qBittorrent.ini",
        ..single("qBittorrent", "AppData/Roaming/qBittorrent", Format::QBittorrent)
    },
    single("Transmission", "AppData/Local/transmission", Format::Transmission),
];

impl Platform {
    #[doc = include_str!("../docs/api/platform_apps.md")]
    #[must_use]
    pub const fn apps(self) -> &'static [App] {
        match self {
            Self::Linux => &LINUX,
            Self::Windows => &WINDOWS,
        }
    }
}

#[doc = include_str!("../docs/api/known_folders.md")]
pub const KNOWN_FOLDERS: [(&str, &str); 3] = [
    ("Telegram", "Downloads/Telegram Desktop"),
    ("JDownloader", "Downloads/JDownloader"),
    ("Steam", "Downloads/Steam"),
];
