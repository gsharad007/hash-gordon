use std::io::{self, BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use hash_gordon::{Desk, Event};

const SCRIPT: &str = include_str!("tray.ps1");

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
    command
}

pub(crate) fn show(mut command: Command, events: Sender<Event>) -> io::Result<JoinHandle<()>> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    let said = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    Ok(thread::spawn(move || {
        heard(said, &events);
        // WHY: the icon is gone, and nothing is to be done about how it ended
        drop(child.wait());
    }))
}

fn heard(said: impl Read, events: &Sender<Event>) {
    let mut said = BufReader::new(said);
    let lines = std::iter::from_fn(move || line(&mut said)).take(MOST_LINES);
    let mut heard = lines.filter_map(|line| Event::parse(line.trim()));
    // WHY: sending fails only when the program that listens has ended
    heard.try_for_each(|event| events.send(event)).unwrap_or_default();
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
    use std::sync::mpsc::channel;

    use hash_gordon::Desk;
    #[cfg(unix)]
    use hash_gordon::Event;

    use super::{MOST_LINES, command, line, show};

    fn desk() -> Desk {
        let history = PathBuf::from("/data/history.tsv");
        Desk { history, program: PathBuf::from("tray"), page: String::new() }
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
        let (events, heard) = channel();
        let mut fake = Command::new("printf");
        fake.arg("settings\\nnonsense\\n quit \\n");
        show(fake, events).expect("started").join().expect("read");
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [Event::Settings, Event::Quit]);
    }

    #[test]
    fn an_icon_that_cannot_start_is_an_error() {
        let (events, _heard) = channel();
        assert!(show(Command::new("/nonexistent/shell"), events).is_err(), "absent");
    }

    #[test]
    fn a_line_is_read_no_further_than_its_limit() {
        let mut said = std::io::Cursor::new([&[b'x'; 200][..], b"\nquit\n"].concat());
        let pieces = std::iter::from_fn(|| line(&mut said)).take(9);
        assert_eq!(pieces.map(|piece| piece.len()).collect::<Vec<_>>(), [64, 64, 64, 9, 5]);
    }

    #[test]
    fn an_icon_that_never_stops_talking_is_given_up_on() {
        let (events, sent) = channel();
        let said = ["\n".repeat(MOST_LINES), "quit\n".to_owned()].concat();
        super::heard(said.as_bytes(), &events);
        assert_eq!(sent.try_iter().count(), 0);
    }
}
