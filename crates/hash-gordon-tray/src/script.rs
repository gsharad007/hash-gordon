use std::io::{self, BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

use hash_gordon::{Desk, Event, live_icon, status};

#[cfg(all(test, windows))]
const SETTINGS: &str = include_str!("settings.ps1");
const SCRIPT: &str = concat!(include_str!("settings.ps1"), include_str!("tray.ps1"));

// WHY: the icon says one short word a line, so a longer one is read in pieces and ignored
const LONGEST_LINE: u64 = 64;
// WHY: far more clicks than a session sees, so a script stuck talking is given up on
const MOST_LINES: usize = 1 << 20;

pub(crate) fn command(desk: &Desk) -> Command {
    let mut command = Command::new("powershell");
    hash_gordon::quiet(&mut command);
    command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]);
    command.env("HASH_GORDON_SETTINGS", desk.history.with_file_name("settings.json"));
    command.env("HASH_GORDON_PARENT", std::process::id().to_string());
    let icon = live_icon(&desk.history, status(&desk.history));
    command.env("HASH_GORDON_ICON", icon);
    command
}

pub(crate) fn show(mut command: Command, events: SyncSender<Event>) -> io::Result<JoinHandle<()>> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    let said = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    Ok(thread::spawn(move || {
        heard(said, &events);
        // WHY: the icon is gone, and nothing is to be done about how it ended
        drop(child.wait());
    }))
}

fn heard(said: impl Read, events: &SyncSender<Event>) {
    let mut said = BufReader::new(said);
    let lines = std::iter::from_fn(move || line(&mut said)).take(MOST_LINES);
    let mut heard = lines.filter_map(|line| Event::parse(line.trim()));
    heard.try_for_each(|event| passed(events, event)).unwrap_or_default();
}

// WHY: a click that finds the queue full is dropped; only a listener that has gone ends the reading
fn passed(events: &SyncSender<Event>, event: Event) -> Result<(), ()> {
    match events.try_send(event) {
        Err(TrySendError::Disconnected(_)) => Err(()),
        _ => Ok(()),
    }
}

fn line(said: &mut impl BufRead) -> Option<String> {
    let mut piece = Vec::new();
    let read = said.by_ref().take(LONGEST_LINE).read_until(b'\n', &mut piece);
    read.is_ok_and(|read| read > 0).then(|| String::from_utf8_lossy(&piece).into_owned())
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::mpsc::sync_channel;

    use hash_gordon::Desk;
    #[cfg(unix)]
    use hash_gordon::Event;

    #[cfg(windows)]
    use super::SETTINGS;
    use super::{MOST_LINES, SCRIPT, command, line, show};

    fn desk() -> Desk {
        let history = PathBuf::from("/data/history.tsv");
        Desk { history, program: PathBuf::from("tray"), page: String::new() }
    }

    #[cfg(unix)]
    #[test]
    fn reading_stops_only_once_nothing_listens() {
        let (events, waiting) = sync_channel(1);
        let click = || Event::parse("scan").expect("a click");
        assert_eq!(super::passed(&events, click()), Ok(()), "queued");
        assert_eq!(super::passed(&events, click()), Ok(()), "full, and dropped");
        drop(waiting);
        assert_eq!(super::passed(&events, click()), Err(()), "gone");
    }

    #[test]
    fn the_script_is_told_where_the_settings_and_its_parent_are() {
        let command = command(&desk());
        assert_eq!(command.get_program(), "powershell");
        let told: Vec<String> =
            command.get_envs().map(|(name, value)| format!("{name:?}={value:?}")).collect();
        let told = told.join(" ");
        let settings = desk().history.with_file_name("settings.json");
        assert!(told.contains(&format!("{:?}", settings.as_os_str())), "{told}");
        assert!(told.contains(&format!("\"{}\"", std::process::id())), "{told}");
        assert!(command.get_args().any(|arg| arg.to_string_lossy().contains("NotifyIcon")));
    }

    #[cfg(unix)]
    #[test]
    fn what_the_icon_says_becomes_events() {
        let (events, heard) = sync_channel(crate::EVENTS);
        let mut fake = Command::new("printf");
        fake.arg("settings\\nnonsense\\n quit \\n");
        show(fake, events).expect("started").join().expect("read");
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [Event::Settings, Event::Quit]);
    }

    #[test]
    fn settings_open_in_a_window_of_the_system_and_not_in_a_browser() {
        assert!(SCRIPT.contains("function New-SettingsWindow"), "a window");
        assert!(!SCRIPT.contains("'settings'"), "nothing asks for the page");
    }

    // WHY: the window writes the settings the watcher reads, so only real PowerShell can show both
    #[cfg(windows)]
    #[test]
    fn what_the_window_saves_is_what_is_read() {
        let folder =
            std::env::temp_dir().join(format!("hash-gordon-window-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let settings = folder.join("settings.json");
        std::fs::write(&settings, r#"{"interval":7,"paused":true}"#).expect("written");
        let script = [SETTINGS, include_str!("tests/window.ps1")].concat();
        let mut asked = Command::new("powershell");
        asked.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        let done = asked.env("HASH_GORDON_SETTINGS", &settings).output().expect("run");
        let said = String::from_utf8_lossy(&done.stdout);
        assert_eq!(said.trim(), "kept", "{}", String::from_utf8_lossy(&done.stderr));
        let history = folder.join("history.tsv");
        let desk = Desk { history, program: PathBuf::from("tray"), page: String::new() };
        assert!(desk.paused(), "the watcher reads what was written");
        let text =
            std::fs::read_to_string(&settings).expect("saved").replace([' ', '\r', '\n'], "");
        for part in [r#""online":true"#, r#""passes":false"#, r#""interval":7"#] {
            assert!(text.contains(part), "{part} in {text}");
        }
    }

    #[test]
    fn an_icon_that_cannot_start_is_an_error() {
        let (events, _heard) = sync_channel(crate::EVENTS);
        assert!(show(Command::new("/nonexistent/shell"), events).is_err(), "absent");
    }

    #[test]
    fn clicks_that_find_the_queue_full_are_dropped() {
        let (events, waiting) = sync_channel(crate::EVENTS);
        super::heard("scan\n".repeat(crate::EVENTS * 3).as_bytes(), &events);
        assert_eq!(waiting.try_iter().count(), crate::EVENTS);
    }

    #[test]
    fn a_line_is_read_no_further_than_its_limit() {
        let mut said = std::io::Cursor::new([&[b'x'; 200][..], b"\nquit\n"].concat());
        let pieces = std::iter::from_fn(|| line(&mut said)).take(9);
        assert_eq!(pieces.map(|piece| piece.len()).collect::<Vec<_>>(), [64, 64, 64, 9, 5]);
    }

    #[test]
    fn an_icon_that_never_stops_talking_is_given_up_on() {
        let (events, sent) = sync_channel(crate::EVENTS);
        let said = ["\n".repeat(MOST_LINES), "quit\n".to_owned()].concat();
        super::heard(said.as_bytes(), &events);
        assert_eq!(sent.try_iter().count(), 0);
    }
}
