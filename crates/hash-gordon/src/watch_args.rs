use crate::{Error, Usage};
use std::ffi::OsString;
use std::path::PathBuf;
use std::slice::Iter;

#[derive(Debug, Default)]
pub(crate) struct Watching {
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) history: Option<PathBuf>,
    pub(crate) key: Option<PathBuf>,
    pub(crate) online: bool,
    pub(crate) detect: bool,
    pub(crate) once: bool,
    pub(crate) interval: Option<u64>,
    pub(crate) settle: Option<u64>,
    pub(crate) depth: Option<u64>,
}

#[derive(Debug)]
pub(crate) enum Autostart {
    On(Box<Watching>),
    Off,
}

type Rest<'a, 'b> = &'a mut Iter<'b, OsString>;

pub(crate) fn autostart(args: &[OsString]) -> Result<Autostart, Error> {
    match args.split_first() {
        Some((first, rest)) if first == "on" => {
            watching(rest).map(|wanted| Autostart::On(Box::new(wanted)))
        }
        Some((first, [])) if first == "off" => Ok(Autostart::Off),
        _ => Err(Usage::AutostartUsage.into()),
    }
}

pub(crate) fn watching(args: &[OsString]) -> Result<Watching, Error> {
    let mut wanted = Watching::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        wanted.take(&arg.to_string_lossy(), &mut rest)?;
    }
    Ok(wanted)
}

impl Watching {
    fn take(&mut self, option: &str, rest: Rest<'_, '_>) -> Result<(), Error> {
        match option {
            "--online" => self.online = true,
            "--once" => self.once = true,
            "--detect" => self.detect = true,
            _ => return self.set(option, value(option, rest)?),
        }
        Ok(())
    }

    fn set(&mut self, option: &str, value: &OsString) -> Result<(), Error> {
        match option {
            "--folder" => self.folders.push(value.into()),
            "--history" => self.history = Some(value.into()),
            "--key" => self.key = Some(value.into()),
            _ => return self.set_time(option, value),
        }
        Ok(())
    }

    fn set_time(&mut self, option: &str, value: &OsString) -> Result<(), Error> {
        let slot = match option {
            "--interval" => &mut self.interval,
            "--settle" => &mut self.settle,
            "--depth" => &mut self.depth,
            _ => return Err(Usage::UnknownOption(option.to_owned()).into()),
        };
        *slot = Some(seconds(option, value)?);
        Ok(())
    }
}

fn value<'a>(option: &str, rest: Rest<'_, 'a>) -> Result<&'a OsString, Error> {
    rest.next().ok_or_else(|| Usage::NoValue(option.to_owned()).into())
}

fn seconds(option: &str, value: &OsString) -> Result<u64, Error> {
    let read = value.to_str().and_then(|value| value.parse().ok());
    read.ok_or_else(|| Usage::NotANumber(option.to_owned()).into())
}
