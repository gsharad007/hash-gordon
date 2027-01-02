use std::ffi::OsString;
use std::mem::replace;
use std::path::PathBuf;
use std::slice::Iter;

use hash_gordon_core::{Records, Then};

use crate::watch_args::{Autostart, Watching, autostart, watching};
use crate::{Change, Request};
use crate::{Error, Usage};

pub(crate) const USAGE: &str = "\
usage: hash-gordon verify <file> [options]
        hash-gordon watch [watch options]
        hash-gordon scan [--history <path>] <file or folder>...
        hash-gordon add [--history <path>] <folder>...
        hash-gordon autostart on [watch options] | off
        hash-gordon detect
        hash-gordon browser install | remove
        hash-gordon icons install | remove
        hash-gordon menu install | remove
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
    --record            write what was found to a hidden record file beside the file
    --scan              have the antivirus scan the file
exit status: 0 verified by signature, 1 failed or flagged as malicious,
2 not verified, 3 error
";

#[derive(Debug)]
pub(crate) enum Command {
    Help,
    Verify(Box<Request>, Then),
    Watch(Box<Watching>),
    Asked(Asked),
    Detect,
    Setup(Setup),
}

#[derive(Debug)]
pub(crate) enum Setup {
    Autostart(Autostart),
    Browser(Change),
    Icons(Change),
    Menu(Change),
}

#[derive(Debug)]
pub(crate) struct Asked {
    pub(crate) what: What,
    pub(crate) history: Option<PathBuf>,
    pub(crate) paths: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Scan,
    Add,
}

pub(crate) fn parse(args: &[OsString]) -> Result<Command, Error> {
    let (first, rest) = args.split_first().ok_or(Usage::UnknownCommand)?;
    if first == "--help" || first == "-h" {
        return Ok(Command::Help);
    }
    let known = command(&first.to_string_lossy(), rest);
    known.unwrap_or_else(|| Err(Usage::UnknownCommand.into()))
}

fn command(first: &str, rest: &[OsString]) -> Option<Result<Command, Error>> {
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

fn extra(first: &str, rest: &[OsString]) -> Option<Result<Command, Error>> {
    match first {
        "detect" if rest.is_empty() => Some(Ok(Command::Detect)),
        "scan" => Some(asked(What::Scan, rest)),
        "add" => Some(asked(What::Add, rest)),
        _ => switched(first, rest),
    }
}

fn switched(first: &str, rest: &[OsString]) -> Option<Result<Command, Error>> {
    let (what, made): (_, fn(Change) -> Setup) = match first {
        "browser" => ("browser", Setup::Browser),
        "icons" => ("icons", Setup::Icons),
        "menu" => ("menu", Setup::Menu),
        _ => return None,
    };
    Some(installing(what, rest).map(made).map(set_up))
}

fn asked(what: What, args: &[OsString]) -> Result<Command, Error> {
    let (history, args) = placed(args);
    // WHY: after -- a name that starts with a dash is still a name
    let args = args.strip_prefix(&[OsString::from("--")]).unwrap_or(args);
    let paths: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();
    let given = !paths.is_empty();
    let asked = Asked { what, history, paths };
    given.then_some(Command::Asked(asked)).ok_or_else(|| Usage::Asked.into())
}

fn placed(args: &[OsString]) -> (Option<PathBuf>, &[OsString]) {
    match args {
        [flag, place, rest @ ..] if flag == "--history" => (Some(place.into()), rest),
        _ => (None, args),
    }
}

fn installing(what: &'static str, args: &[OsString]) -> Result<Change, Error> {
    match args {
        [one] if one == "install" => Ok(Change::Install),
        [one] if one == "remove" => Ok(Change::Remove),
        _ => Err(Usage::Installing(what).into()),
    }
}

fn verifying(args: &[OsString]) -> Result<Command, Error> {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    let record = Records { keep: has("--record"), hide: true };
    let then = Then { record, scan: has("--scan"), passes: false };
    let rest = args.iter().filter(|arg| *arg != "--record" && *arg != "--scan");
    let rest: Vec<OsString> = rest.cloned().collect();
    verify(&rest).map(|wanted| Command::Verify(Box::new(wanted), then))
}

fn verify(args: &[OsString]) -> Result<Request, Error> {
    let mut wanted = Request::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        wanted.take(arg, &mut rest)?;
    }
    let given = !wanted.file.as_os_str().is_empty();
    given.then_some(wanted).ok_or_else(|| Usage::NoFile.into())
}

impl Request {
    fn take(&mut self, arg: &OsString, rest: &mut Iter<'_, OsString>) -> Result<(), Error> {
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

    fn set(&mut self, option: &str, value: Option<&OsString>) -> Result<(), Error> {
        let slot = self.slot(option)?;
        let value = value.ok_or_else(|| Usage::NoValue(option.to_owned()))?;
        once(option, slot.replace(value.into()).is_none())
    }

    fn slot(&mut self, option: &str) -> Result<&mut Option<PathBuf>, Error> {
        match option {
            "--checksums" => Ok(&mut self.checksums),
            "--expect" => Ok(&mut self.expect),
            "--url" => Ok(&mut self.url),
            "--name" => Ok(&mut self.name),
            "--history" => Ok(&mut self.history),
            _ => self.signing_slot(option),
        }
    }

    fn signing_slot(&mut self, option: &str) -> Result<&mut Option<PathBuf>, Error> {
        match option {
            "--signature" => Ok(&mut self.signature),
            "--key" => Ok(&mut self.key),
            _ => Err(Usage::UnknownOption(option.to_owned()).into()),
        }
    }
}

fn once(what: &str, fresh: bool) -> Result<(), Error> {
    fresh.then_some(()).ok_or_else(|| Usage::Twice(what.to_owned()).into())
}
