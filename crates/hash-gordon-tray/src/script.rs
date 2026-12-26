use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use hash_gordon::{Desk, Event};

const SCRIPT: &str = include_str!("tray.ps1");

pub(crate) fn command(desk: &Desk) -> Command {
    let mut command = Command::new("powershell");
    hash_gordon::quiet(&mut command);
    command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]);
    command.env("HASH_GORDON_SETTINGS", desk.history.with_file_name("settings.json"));
    command.env("HASH_GORDON_PARENT", std::process::id().to_string());
    command
}

pub(crate) fn show(mut command: Command, events: Sender<Event>) -> Option<JoinHandle<()>> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    let said = child.stdout.take()?;
    Some(thread::spawn(move || {
        heard(said, &events);
        // WHY: the icon is gone, and nothing is to be done about how it ended
        drop(child.wait());
    }))
}

fn heard(said: impl Read, events: &Sender<Event>) {
    let lines = BufReader::new(said).lines().map_while(Result::ok);
    for event in lines.filter_map(|line| Event::parse(line.trim())) {
        if events.send(event).is_err() {
            break;
        }
    }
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

    use super::{command, show};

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
    fn an_icon_that_cannot_start_is_none() {
        let (events, _heard) = channel();
        assert!(show(Command::new("/nonexistent/shell"), events).is_none(), "absent");
    }
}
