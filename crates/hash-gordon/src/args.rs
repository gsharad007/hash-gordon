use std::ffi::OsString;
use std::mem::replace;
use std::path::PathBuf;
use std::slice::Iter;

pub(crate) const USAGE: &str = "\
usage: hash-gordon verify <file> [options]
    --checksums <list>  compare with this checksum list too, besides those beside the file
    --expect <hex>      compare with this hash
    --online            ask CIRCL about the file's SHA-256; nothing is sent without this
    --url <address>     with --online, also ask the server the file came from
    --signature <sig>   a Minisign or OpenPGP signature of the checksum list, else of the file
    --key <pubkey>      the publisher's public key, got from somewhere you trust
    --name <name>       look up and remember the file under this name
    --history <path>    where to keep the history
    --accept-change     remember new bytes under a name seen before, and log that
exit status: 0 verified by signature, 1 failed or flagged as malicious,
2 not verified, 3 error
";

#[derive(Debug)]
pub(crate) enum Command {
    Help,
    Verify(Box<Verify>),
}

#[derive(Debug, Default)]
pub(crate) struct Verify {
    pub(crate) file: PathBuf,
    pub(crate) checksums: Option<PathBuf>,
    pub(crate) expect: Option<PathBuf>,
    pub(crate) name: Option<PathBuf>,
    pub(crate) history: Option<PathBuf>,
    pub(crate) accept_change: bool,
    pub(crate) url: Option<PathBuf>,
    pub(crate) online: bool,
    pub(crate) signature: Option<PathBuf>,
    pub(crate) key: Option<PathBuf>,
}

pub(crate) fn parse(args: &[OsString]) -> Result<Command, String> {
    match args.split_first() {
        Some((first, [])) if first == "--help" => Ok(Command::Help),
        Some((first, rest)) if first == "verify" => {
            verify(rest).map(|wanted| Command::Verify(Box::new(wanted)))
        }
        _ => Err("expected: verify <file> (see --help)".to_owned()),
    }
}

fn verify(args: &[OsString]) -> Result<Verify, String> {
    let mut wanted = Verify::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        wanted.take(arg, &mut rest)?;
    }
    let given = !wanted.file.as_os_str().is_empty();
    given.then_some(wanted).ok_or_else(|| "give one file to verify".to_owned())
}

impl Verify {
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
