use std::ffi::OsString;
use std::path::PathBuf;
use std::slice::Iter;

#[derive(Debug)]
pub(crate) struct Watching {
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) history: Option<PathBuf>,
    pub(crate) key: Option<PathBuf>,
    pub(crate) online: bool,
    pub(crate) once: bool,
    pub(crate) interval: u64,
    pub(crate) settle: u64,
}

#[derive(Debug)]
pub(crate) enum Autostart {
    On(Box<Watching>),
    Off,
}

type Rest<'a, 'b> = &'a mut Iter<'b, OsString>;

pub(crate) fn autostart(args: &[OsString]) -> Result<Autostart, String> {
    match args.split_first() {
        Some((first, rest)) if first == "on" => {
            watching(rest).map(|wanted| Autostart::On(Box::new(wanted)))
        }
        Some((first, [])) if first == "off" => Ok(Autostart::Off),
        _ => Err("expected: autostart on [watch options], or autostart off".to_owned()),
    }
}

pub(crate) fn watching(args: &[OsString]) -> Result<Watching, String> {
    let mut wanted = Watching::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        wanted.take(&arg.to_string_lossy(), &mut rest)?;
    }
    Ok(wanted)
}

impl Watching {
    const fn new() -> Self {
        let folders = Vec::new();
        let (history, key) = (None, None);
        Self { folders, history, key, online: false, once: false, interval: 5, settle: 30 }
    }

    fn take(&mut self, option: &str, rest: Rest<'_, '_>) -> Result<(), String> {
        match option {
            "--online" => self.online = true,
            "--once" => self.once = true,
            _ => return self.set(option, value(option, rest)?),
        }
        Ok(())
    }

    fn set(&mut self, option: &str, value: &OsString) -> Result<(), String> {
        match option {
            "--folder" => self.folders.push(value.into()),
            "--history" => self.history = Some(value.into()),
            "--key" => self.key = Some(value.into()),
            _ => return self.set_time(option, value),
        }
        Ok(())
    }

    fn set_time(&mut self, option: &str, value: &OsString) -> Result<(), String> {
        let slot = match option {
            "--interval" => &mut self.interval,
            "--settle" => &mut self.settle,
            _ => return Err(format!("unknown option {option}")),
        };
        *slot = seconds(option, value)?;
        Ok(())
    }
}

fn value<'a>(option: &str, rest: Rest<'_, 'a>) -> Result<&'a OsString, String> {
    rest.next().ok_or_else(|| format!("{option} needs a value"))
}

fn seconds(option: &str, value: &OsString) -> Result<u64, String> {
    let read = value.to_str().and_then(|value| value.parse().ok());
    read.ok_or_else(|| format!("{option} wants a number of seconds"))
}
