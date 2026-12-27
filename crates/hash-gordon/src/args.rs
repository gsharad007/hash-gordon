use std::ffi::OsString;
use std::mem::replace;
use std::path::PathBuf;
use std::slice::Iter;

use hash_gordon_core::Then;

use crate::Request;
use crate::watch_args::{Autostart, Watching, autostart, watching};

pub(crate) const USAGE: &str = "\
usage: hash-gordon verify <file> [options]
        hash-gordon watch [watch options]
        hash-gordon autostart on [watch options] | off
        hash-gordon detect
        hash-gordon browser install | remove
        hash-gordon icons install | remove
watch options: --folder <dir> (repeatable), --detect, --online, --key <pubkey>, --history <path>,
    --interval <seconds>, --settle <seconds>, --depth <levels of subfolders>, --once
verify options:
    --checksums <list>  compare with this checksum list too, besides those beside the file
    --expect <hex>      compare with this hash
    --online            ask CIRCL, deps.dev and Software Heritage about the file's SHA-256;
                        nothing is sent without this
    --url <address>     with --online, also ask the server the file came from
    --signature <sig>   a Minisign or OpenPGP signature of the checksum list, else of the file
    --key <pubkey>      the publisher's public key, got from somewhere you trust
    --name <name>       look up and remember the file under this name
    --history <path>    where to keep the history
    --accept-change     remember new bytes under a name seen before, and log that
    --record            write what was found to a record file beside the file
    --scan              have the antivirus scan the file
exit status: 0 verified by signature, 1 failed or flagged as malicious,
2 not verified, 3 error
";

#[derive(Debug)]
pub(crate) enum Command {
    Help,
    Verify(Box<Request>, Then),
    Watch(Box<Watching>),
    Detect,
    Setup(Setup),
}

#[derive(Debug)]
pub(crate) enum Setup {
    Autostart(Autostart),
    Browser(bool),
    Icons(bool),
}

const UNKNOWN: &str = "expected: verify, watch, autostart, detect, browser or icons (see --help)";

pub(crate) fn parse(args: &[OsString]) -> Result<Command, String> {
    let (first, rest) = args.split_first().ok_or_else(|| UNKNOWN.to_owned())?;
    if first == "--help" || first == "-h" {
        return Ok(Command::Help);
    }
    let known = command(&first.to_string_lossy(), rest);
    known.unwrap_or_else(|| Err(UNKNOWN.to_owned()))
}

fn command(first: &str, rest: &[OsString]) -> Option<Result<Command, String>> {
    match first {
        "verify" => Some(verifying(rest)),
        "watch" => Some(watching(rest).map(|wanted| Command::Watch(Box::new(wanted)))),
        "autostart" => Some(autostart(rest).map(Setup::Autostart).map(set_up)),
        _ => extra(first, rest),
    }
}

const fn set_up(wanted: Setup) -> Command {
    Command::Setup(wanted)
}

fn extra(first: &str, rest: &[OsString]) -> Option<Result<Command, String>> {
    match first {
        "detect" if rest.is_empty() => Some(Ok(Command::Detect)),
        "browser" => Some(installing(first, rest).map(Setup::Browser).map(set_up)),
        "icons" => Some(installing(first, rest).map(Setup::Icons).map(set_up)),
        _ => None,
    }
}

fn installing(what: &str, args: &[OsString]) -> Result<bool, String> {
    match args {
        [one] if one == "install" => Ok(true),
        [one] if one == "remove" => Ok(false),
        _ => Err(format!("expected: {what} install, or {what} remove")),
    }
}

fn verifying(args: &[OsString]) -> Result<Command, String> {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    let then = Then { record: has("--record"), scan: has("--scan"), passes: false };
    let rest = args.iter().filter(|arg| *arg != "--record" && *arg != "--scan");
    let rest: Vec<OsString> = rest.cloned().collect();
    verify(&rest).map(|wanted| Command::Verify(Box::new(wanted), then))
}

fn verify(args: &[OsString]) -> Result<Request, String> {
    let mut wanted = Request::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        wanted.take(arg, &mut rest)?;
    }
    let given = !wanted.file.as_os_str().is_empty();
    given.then_some(wanted).ok_or_else(|| "give one file to verify".to_owned())
}

impl Request {
    fn take(&mut self, arg: &OsString, rest: &mut Iter<'_, OsString>) -> Result<(), String> {
        match arg.to_str() {
            Some(flag @ ("--accept-change" | "--online")) => {
                once(flag, !replace(self.flag(flag), true))
            }
            Some(option) if option.starts_with('-') => self.set(option, rest.next()),
            _ => once("a file", replace(&mut self.file, arg.into()).as_os_str().is_empty()),
        }
    }

    fn flag(&mut self, flag: &str) -> &mut bool {
        if flag == "--online" { &mut self.online } else { &mut self.accept_change }
    }

    fn set(&mut self, option: &str, value: Option<&OsString>) -> Result<(), String> {
        let slot = self.slot(option)?;
        let value = value.ok_or_else(|| format!("{option} needs a value"))?;
        once(option, slot.replace(value.into()).is_none())
    }

    fn slot(&mut self, option: &str) -> Result<&mut Option<PathBuf>, String> {
        match option {
            "--checksums" => Ok(&mut self.checksums),
            "--expect" => Ok(&mut self.expect),
            "--url" => Ok(&mut self.url),
            "--name" => Ok(&mut self.name),
            "--history" => Ok(&mut self.history),
            _ => self.signing_slot(option),
        }
    }

    fn signing_slot(&mut self, option: &str) -> Result<&mut Option<PathBuf>, String> {
        match option {
            "--signature" => Ok(&mut self.signature),
            "--key" => Ok(&mut self.key),
            _ => Err(format!("unknown option {option}")),
        }
    }
}

fn once(what: &str, fresh: bool) -> Result<(), String> {
    fresh.then_some(()).ok_or_else(|| format!("{what} is given twice"))
}
