use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::waits::{self, QUICK};
use crate::{files, icons};

const SHOW: &str = "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; \
        $n = New-Object System.Windows.Forms.NotifyIcon; \
        $i, $t = if ($env:HASH_GORDON_URGENT) { 'Warning', 'Warning' } \
        else { 'Information', 'Info' }; \
        $n.Icon = if ($env:HASH_GORDON_ICON -and (Test-Path -LiteralPath $env:HASH_GORDON_ICON)) \
        { New-Object System.Drawing.Icon($env:HASH_GORDON_ICON) } \
        else { [System.Drawing.SystemIcons]::$i }; $n.Visible = $true; \
        $n.ShowBalloonTip(10000, 'Hash Gordon', $env:HASH_GORDON_ALERT, $t); \
        Start-Sleep 10; $n.Dispose()";

#[doc = include_str!("../docs/api/alert.md")]
pub fn alert(text: &str) {
    let mut command = notifier(cfg!(windows), text);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    iconed(&mut command, &|name| std::env::var_os(name));
    // WHY: a desktop without a notifier still has the log
    drop(shown(command));
}

fn iconed(command: &mut Command, env: &dyn Fn(&str) -> Option<OsString>) {
    let history = files::history_place(None, env);
    if let Ok(history) = history {
        command.env("HASH_GORDON_ICON", icons::app_place(&history));
    }
}

fn shown(mut command: Command) -> std::io::Result<()> {
    if cfg!(windows) {
        return command.spawn().map(drop);
    }
    waits::status(&mut command, QUICK).map(drop)
}

fn notifier(windows: bool, text: &str) -> Command {
    if windows { balloon(text) } else { note(text) }
}

// WHY: a failure has to stay until it is seen, and a pass must not
fn urgent(text: &str) -> bool {
    ["FAILED", "MALWARE", "ERROR"].iter().any(|word| text.starts_with(word))
}

fn note(text: &str) -> Command {
    let plain = text.replace(['<', '>', '&'], " ");
    let mut command = Command::new("notify-send");
    let urgency = if urgent(text) { "--urgency=critical" } else { "--urgency=normal" };
    command.args([urgency, "--icon=hash-gordon", "--", "Hash Gordon", &plain]);
    command
}

fn balloon(text: &str) -> Command {
    let mut command = Command::new("powershell");
    quiet(&mut command).args(["-NoProfile", "-NonInteractive", "-Command", SHOW]);
    command.env("HASH_GORDON_ALERT", text);
    if urgent(text) {
        command.env("HASH_GORDON_URGENT", "1");
    }
    command
}

#[doc = include_str!("../docs/api/quiet.md")]
pub fn quiet(command: &mut Command) -> &mut Command {
    command.env_remove("HASH_GORDON_ALERT").env_remove("HASH_GORDON_URGENT");
    command.env_remove("HASH_GORDON_ICON");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
    }
    command
}

#[doc = include_str!("../docs/api/open.md")]
pub fn open(target: &str) {
    started(opener(cfg!(windows), target), &alert);
}

fn started(mut command: Command, told: &dyn Fn(&str)) {
    if let Err(error) = command.spawn() {
        let program = command.get_program().display();
        told(&format!("ERROR: {program} could not be run: {error}"));
    }
}

// WHY: Windows often has no program for the log's kind of file, and then nothing happens
fn viewer(windows: bool, target: &str) -> (&'static str, &'static [&'static str]) {
    let log = Path::new(target).extension().is_some_and(|kind| kind == "tsv");
    match windows {
        true if log => ("notepad", &[]),
        true => ("rundll32", &["url.dll,FileProtocolHandler"]),
        false => ("xdg-open", &[]),
    }
}

fn opener(windows: bool, target: &str) -> Command {
    let (program, first) = viewer(windows, target);
    let mut command = Command::new(program);
    quiet(&mut command).args(first).arg(target);
    command
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    use super::{iconed, notifier, opener, started};

    fn said(command: &Command) -> String {
        let args = command.get_args().map(|arg| arg.to_string_lossy().into_owned());
        let envs = command.get_envs().filter_map(|(_, value)| value);
        let envs = envs.map(|value| value.to_string_lossy().into_owned());
        let program = command.get_program().to_string_lossy().into_owned();
        std::iter::once(program).chain(args).chain(envs).collect::<Vec<_>>().join("|")
    }

    #[test]
    fn linux_is_told_through_notify_send_without_markup() {
        let said = said(&notifier(false, "<b>&x"));
        assert_eq!(said, "notify-send|--urgency=normal|--icon=hash-gordon|--|Hash Gordon| b  x");
    }

    #[test]
    fn windows_is_told_through_powershell_with_the_text_kept_out_of_the_script() {
        let said = said(&notifier(true, "';evil"));
        assert!(
            said.starts_with("powershell|-NoProfile|-NonInteractive|-Command|Add-Type"),
            "{said}"
        );
        assert!(said.contains("$env:HASH_GORDON_ALERT") && said.ends_with("|';evil"), "{said}");
        assert_eq!(said.matches("evil").count(), 1, "{said}");
    }

    #[test]
    fn a_notice_is_told_where_the_icon_is() {
        let home = if cfg!(windows) { r"C:\me" } else { "/home/me" };
        let mut command = Command::new("notify-send");
        iconed(&mut command, &|name| (name == "HOME").then(|| home.into()));
        let place: PathBuf =
            [home, ".local/share", "hash-gordon", "icons", "hash-gordon.ico"].iter().collect();
        let told = command.get_envs().find_map(|(_, value)| value).map(PathBuf::from);
        assert_eq!(told, Some(place));
    }

    #[test]
    fn only_trouble_is_urgent() {
        for trouble in ["FAILED a", "MALWARE a", "ERROR a"] {
            assert!(said(&notifier(false, trouble)).contains("=critical"), "{trouble}");
            assert!(said(&notifier(true, trouble)).ends_with("|1"), "{trouble}");
        }
        assert!(!said(&notifier(true, "VERIFIED a")).ends_with("|1"));
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_program_that_cannot_be_run_is_told() {
        let told = std::cell::RefCell::new(String::new());
        let heard = |text: &str| told.borrow_mut().push_str(text);
        started(Command::new("/nonexistent/opener"), &heard);
        let told = told.borrow();
        assert!(told.starts_with("ERROR: /nonexistent/opener could not be run"), "{told}");
    }

    #[test]
    fn each_system_opens_in_the_users_program() {
        assert_eq!(said(&opener(false, "a b")), "xdg-open|a b");
        assert_eq!(said(&opener(true, "a")), "rundll32|url.dll,FileProtocolHandler|a");
        assert_eq!(said(&opener(true, "a\\watch.tsv")), "notepad|a\\watch.tsv", "the log");
    }
}
