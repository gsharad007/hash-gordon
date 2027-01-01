use super::desk::chosen;
use crate::{Head, Page, Settings, Submitted, decoded};

#[test]
fn a_form_decodes_and_fills_the_settings() {
    let body = "folders=%2Fa%0D%0A+%2Fb+&key=&interval=7&settle=0&detect=on&autostart=on";
    let read = Submitted::read(body).expect("well formed");
    assert_eq!(read.settings.folders, ["/a", "/b"]);
    assert_eq!((read.settings.key, read.settings.interval, read.settings.settle), (None, 7, 0));
    assert!(read.settings.detect && read.autostart, "ticked");
    assert!(!read.settings.online && !read.settings.paused, "unticked stays off");
    let all = Submitted::read("online=on&paused=on&key=%2Fk").expect("well formed");
    assert!(all.settings.online && all.settings.paused && !all.autostart, "ticked");
    let then = |body: &str| {
        let then = Submitted::read(body).expect("well formed").settings.then;
        [then.record.keep, then.record.hide, then.scan, then.passes]
    };
    assert_eq!(then(""), [false; 4]);
    assert_eq!(then("record=on"), [true, false, false, false]);
    assert_eq!(then("hide=on"), [false, true, false, false]);
    assert_eq!(then("scan=on"), [false, false, true, false]);
    assert_eq!(then("passes=on"), [false, false, false, true]);
    assert_eq!(all.settings.key.as_deref(), Some("/k"));
    for bad in ["x=1", "interval=0", "interval=a", "settle=-1", "key=%", "key=%z1", "key=%ff"] {
        assert_eq!(Submitted::read(bad), None, "{bad}");
    }
    assert_eq!(
        decoded("a&&b=%41"),
        Some(vec![("a".into(), String::new()), ("b".into(), "A".into())])
    );
}

#[test]
fn a_request_needs_the_right_host_and_secret() {
    let text = "POST /s3 HTTP/1.1\r\nHOST: here:1\r\nContent-Length: 12\r\nX: y\r\n\r\n";
    let head = Head::read(text).expect("readable");
    assert_eq!((head.method.as_str(), head.path.as_str(), head.length), ("POST", "/s3", 12));
    assert!(head.allows("here:1", "s3"), "right");
    assert!(!head.allows("evil:1", "s3"), "rebound");
    assert!(!head.allows("here:1", "s"), "wrong secret");
    assert_eq!(Head::read("GET"), None, "no path");
    assert_eq!(Head::read("GET /\r\nContent-Length: x"), None, "bad length");
}

#[test]
fn the_page_shows_what_it_is_given_and_nothing_runs() {
    let settings = chosen();
    let watched = [("<app>".to_owned(), "/dir".to_owned())];
    let recent = ["MATCHES <script>".to_owned()];
    let page = Page {
        settings: &settings,
        watched: &watched,
        recent: &recent,
        autostart: true,
        said: "ok",
    };
    let html = page.html();
    let tab = "<link rel=\"icon\" href=\"data:image/svg+xml,%3Csvg ";
    assert!(html.contains(tab) && html.contains("fill='%23452"), "{html}");
    for part in [
        "name=\"detect\" checked",
        "name=\"online\"> ",
        "name=\"paused\" checked",
        "name=\"autostart\" checked",
        "name=\"record\"> ",
        "name=\"scan\" checked",
        "name=\"passes\"> ",
        "value=\"9\"",
        "value=\"0\"",
        "value=\"/k.pub\"",
        "/a\n/b &quot;c&quot;</textarea>",
        "/dir &mdash; &lt;app&gt;",
        "MATCHES &lt;script&gt;",
        "<p role=\"status\">ok</p>",
        "method=\"post\"",
        "</body></html>",
    ] {
        assert!(html.contains(part), "{part} in {html}");
    }
    assert!(!html.contains("<script>") && !html.contains("<app>"), "escaped");
}

#[test]
fn the_page_keeps_what_few_need_under_advanced() {
    let settings = Settings::default();
    let page = Page { settings: &settings, watched: &[], recent: &[], autostart: false, said: "" };
    let html = page.html();
    let (plain, advanced) =
        html.split_once("<details><summary>Advanced</summary>").expect("folded");
    for name in ["folders", "online", "autostart", "passes"] {
        assert!(plain.contains(&format!("name=\"{name}\"")), "{name} in {plain}");
    }
    for name in ["detect", "paused", "key", "record", "scan", "interval", "settle", "depth"] {
        assert!(advanced.contains(&format!("name=\"{name}\"")), "{name} in {advanced}");
    }
}
