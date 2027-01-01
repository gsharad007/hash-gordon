use crate::Records;
use crate::Settings;
use crate::{Status, app_svg};

#[doc = include_str!("../docs/api/page.md")]
#[derive(Clone, Debug)]
pub struct Page<'a> {
    #[doc = include_str!("../docs/api/page_settings.md")]
    pub settings: &'a Settings,
    #[doc = include_str!("../docs/api/page_watched.md")]
    pub watched: &'a [(String, String)],
    #[doc = include_str!("../docs/api/page_recent.md")]
    pub recent: &'a [String],
    #[doc = include_str!("../docs/api/page_autostart.md")]
    pub autostart: bool,
    #[doc = include_str!("../docs/api/page_said.md")]
    pub said: &'a str,
}

#[doc = include_str!("../docs/api/escaped.md")]
#[must_use]
pub fn escaped(text: &str) -> String {
    let named = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    named.replace('"', "&quot;").replace('\'', "&#39;")
}

const ASK_ONLINE: &str =
    "Check files against online databases (sends a fingerprint, never the file)";

const HEAD: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width\"><title>Hash Gordon</title><style>\
body{font:15px system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem}\
textarea,input[type=text]{width:100%;box-sizing:border-box;font:inherit}\
label{display:block;margin:.6rem 0}button{font:inherit;padding:.4rem 1.2rem}\
pre{overflow-x:auto;background:#8881;padding:.6rem}\
@media(prefers-color-scheme:dark){body{background:#1b1b1f;color:#eee}}\
</style></head><body><h1>Hash Gordon</h1>";

impl Page<'_> {
    #[doc = include_str!("../docs/api/page_html.md")]
    #[must_use]
    pub fn html(&self) -> String {
        let said = format!("<p role=\"status\">{}</p>", escaped(self.said));
        let parts = [headed(), said, self.form(), self.folders(), self.log()];
        [parts.concat(), "</body></html>".to_owned()].concat()
    }

    fn form(&self) -> String {
        let parts = [self.places(), self.switches(), self.advanced()];
        let button = "<button>Save</button></form>";
        format!("<form method=\"post\">{}{button}", parts.concat())
    }

    fn places(&self) -> String {
        let folders = escaped(&self.settings.folders.join("\n"));
        let area = "Folders to check, one a line (with none, your Downloads folder)";
        format!("<label>{area}<textarea name=\"folders\" rows=\"3\">{folders}</textarea></label>")
    }

    fn switches(&self) -> String {
        let online = tick("online", self.settings.online, ASK_ONLINE);
        let start = tick("autostart", self.autostart, "Start when I log in");
        let passes = "Notify me about every checked download, not only problems";
        [online, start, tick("passes", self.settings.then.passes, passes)].concat()
    }

    fn advanced(&self) -> String {
        let parts = [self.results(), self.key(), self.numbers()].concat();
        format!("<details><summary>Advanced</summary>{parts}</details>")
    }

    fn results(&self) -> String {
        let settings = self.settings;
        let detect = tick("detect", settings.detect, "Also check where download apps save");
        let paused = tick("paused", settings.paused, "Paused");
        let record = self.records();
        let scan = tick("scan", settings.then.scan, "Scan each download with the antivirus");
        [detect, paused, record, scan].concat()
    }

    fn records(&self) -> String {
        let Records { keep, hide } = self.settings.then.record;
        let kept = tick("record", keep, "Keep a report file next to each download");
        [kept, tick("hide", hide, "Hide the report files")].concat()
    }

    fn key(&self) -> String {
        let key = escaped(self.settings.key.as_deref().unwrap_or_default());
        let field = "Publisher's public key file, for checking signed downloads";
        format!("<label>{field}<input type=\"text\" name=\"key\" value=\"{key}\"></label>")
    }

    fn numbers(&self) -> String {
        let interval = number("interval", self.settings.interval, "Seconds between looks");
        let settle = number("settle", self.settings.settle, "Seconds a file must be unchanged");
        let depth = number("depth", self.settings.depth, "Levels of subfolders to look into");
        [interval, settle, depth].concat()
    }

    fn folders(&self) -> String {
        let row = |(app, folder): &(String, String)| {
            format!("<li>{} &mdash; {}</li>", escaped(folder), escaped(app))
        };
        let rows: String = self.watched.iter().map(row).collect();
        format!("<h2>Watched now</h2><ul>{rows}</ul>")
    }

    fn log(&self) -> String {
        let lines: Vec<String> = self.recent.iter().map(|line| escaped(line)).collect();
        format!("<h2>Recent downloads</h2><pre>{}</pre>", lines.join("\n"))
    }
}

// WHY: the page is one file, so its tab's icon travels inside it
fn headed() -> String {
    let quoted = app_svg(Status::Idle).replace('"', "'").replace('\n', "");
    let data = quoted.replace('#', "%23").replace('<', "%3C").replace('>', "%3E");
    let link = format!("<link rel=\"icon\" href=\"data:image/svg+xml,{data}\">");
    HEAD.replacen("<style>", &[&link, "<style>"].concat(), 1)
}

fn tick(name: &str, on: bool, text: &str) -> String {
    let checked = if on { " checked" } else { "" };
    format!("<label><input type=\"checkbox\" name=\"{name}\"{checked}> {text}</label>")
}

fn number(name: &str, value: u64, text: &str) -> String {
    format!(
        "<label>{text} <input type=\"number\" name=\"{name}\" value=\"{value}\" min=\"0\"></label>"
    )
}
