use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};

use hash_gordon_core::{Algorithm, Claim, Fingerprint, History, Name, Verdict};

use crate::held::{self, LARGEST_GIVEN, LARGEST_KEPT};
use crate::{clock, lanes};

pub(crate) fn fingerprint(path: &Path) -> Result<Fingerprint, String> {
    let mut file = open(path)?;
    let (read, print) = lanes::hashed(|each| pieces(&mut file, each));
    read.map_err(|error| told(path, &error))?;
    Ok(print)
}

pub(crate) fn open(path: &Path) -> Result<File, String> {
    held::regular(path).and_then(File::open).map_err(|error| told(path, &error))
}

pub(crate) fn pieces(from: &mut dyn Read, each: &mut dyn FnMut(&[u8])) -> io::Result<()> {
    let mut piece = vec![0; 1 << 20];
    while let read @ 1.. = from.read(&mut piece)? {
        each(piece.get(..read).unwrap_or_default());
    }
    Ok(())
}

pub(crate) fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    held::bytes(path, LARGEST_GIVEN).map_err(|error| told(path, &error))
}

fn told(path: &Path, error: &io::Error) -> String {
    format!("{}: {error}", path.display())
}

pub(crate) fn history_place(
    given: Option<&Path>,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, String> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let data = set("XDG_DATA_HOME")
        .or_else(|| set("LOCALAPPDATA"))
        .or_else(|| set("HOME").map(|home| home.join(".local/share")));
    given
        .map(Path::to_path_buf)
        .or_else(|| data.map(|data| data.join("hash-gordon").join("history.tsv")))
        .ok_or_else(|| "no home folder for the history: give --history".to_owned())
}

pub(crate) struct Settled {
    pub(crate) verdict: Verdict,
    pub(crate) replaced: Option<String>,
}

type Kept<'a> = (&'a Claim, &'a Fingerprint, Option<&'a str>);

pub(crate) struct Store {
    place: PathBuf,
    _lock: File,
}

impl Store {
    pub(crate) fn open(place: PathBuf) -> Result<Self, String> {
        let lock = locked(&place).map_err(|error| told(&place, &error))?;
        Ok(Self { place, _lock: lock })
    }

    pub(crate) fn settle(&self, claim: &Claim, file: &Fingerprint) -> Result<Settled, String> {
        let history = self.load()?;
        let verdict = history.judge(claim, file);
        let replaced = history.replaced(&claim.name, file);
        let settled = Settled { verdict, replaced };
        if !verdict.is_failure() {
            self.keep(history, (claim, file, settled.replaced.as_deref()))?;
        }
        Ok(settled)
    }

    fn keep(&self, mut history: History, seen: Kept<'_>) -> Result<(), String> {
        let (claim, file, replaced) = seen;
        if let Some(old) = replaced {
            self.log([old, &file.hex(Algorithm::Sha256)], &claim.name)?;
        }
        history.remember(claim.name.clone(), file);
        self.save(&history)
    }

    fn log(&self, [old, new]: [&str; 2], name: &Name) -> Result<(), String> {
        let line = format!("{}\taccepted\t{old}\t{new}\t{}\n", clock::seconds(), name.text());
        let place = beside(&self.place, ".log");
        append(&place, &line)
    }

    pub(crate) fn load(&self) -> Result<History, String> {
        let text = text_or_empty(&self.place)?;
        History::parse(&text).map_err(|bad| {
            format!("{}: line {} of the history is damaged", self.place.display(), bad.0)
        })
    }

    pub(crate) fn save(&self, history: &History) -> Result<(), String> {
        replace(&self.place, &history.to_text()).map_err(|error| told(&self.place, &error))
    }
}

fn beside(place: &Path, suffix: &str) -> PathBuf {
    let mut name = place.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

pub(crate) fn append(place: &Path, line: &str) -> Result<(), String> {
    appended(place, line).map_err(|error| told(place, &error))
}

fn appended(place: &Path, line: &str) -> io::Result<()> {
    let mut file = File::options().create(true).append(true).open(place)?;
    file.write_all(line.as_bytes())?;
    file.sync_all()
}

pub(crate) fn text_or_empty(place: &Path) -> Result<String, String> {
    match held::text(place, LARGEST_KEPT) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(told(place, &error)),
    }
}

pub(crate) fn opened(place: &Path) -> Result<File, String> {
    lock_file(place).map_err(|error| told(place, &error))
}

fn locked(place: &Path) -> io::Result<File> {
    let lock = lock_file(&beside(place, ".lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn lock_file(place: &Path) -> io::Result<File> {
    if let Some(folder) = place.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        fs::create_dir_all(folder)?;
    }
    File::options().create(true).read(true).append(true).open(place)
}

fn replace(place: &Path, text: &str) -> io::Result<()> {
    let fresh = beside(place, ".new");
    let mut file = File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(fresh, place)
}
