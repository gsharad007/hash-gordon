use std::ffi::OsString;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hash_gordon_core::{Algorithm, Claim, Fingerprint, History, Name, Verdict};

use crate::Error;
use crate::held::{self, LARGEST_GIVEN, LARGEST_KEPT};
use crate::waits::QUICK;
use crate::{clock, lanes};

const POLL: Duration = Duration::from_millis(10);

pub(crate) fn fingerprint(path: &Path) -> Result<Fingerprint, Error> {
    let mut file = open(path)?;
    let (read, print) = lanes::hashed(|each| pieces(&mut file, each));
    read.map_err(Error::at(path))?;
    Ok(print)
}

pub(crate) fn open(path: &Path) -> Result<File, Error> {
    held::regular(path).and_then(File::open).map_err(Error::at(path))
}

pub(crate) fn pieces(from: &mut dyn Read, each: &mut dyn FnMut(&[u8])) -> io::Result<()> {
    let mut piece = vec![0; 1 << 20];
    while let read @ 1.. = from.read(&mut piece)? {
        each(piece.get(..read).unwrap_or_default());
    }
    Ok(())
}

pub(crate) fn bytes(path: &Path) -> Result<Vec<u8>, Error> {
    held::bytes(path, LARGEST_GIVEN).map_err(Error::at(path))
}

pub(crate) fn history_place(
    given: Option<&Path>,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, Error> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let data = set("XDG_DATA_HOME")
        .or_else(|| set("LOCALAPPDATA"))
        .or_else(|| set("HOME").map(|home| home.join(".local/share")));
    given
        .map(Path::to_path_buf)
        .or_else(|| data.map(|data| data.join("hash-gordon").join("history.tsv")))
        .ok_or(Error::NoHistoryPlace)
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
    pub(crate) fn open(place: PathBuf) -> Result<Self, Error> {
        let lock = locked(&place, QUICK)?;
        Ok(Self { place, _lock: lock })
    }

    pub(crate) fn settle(&self, claim: &Claim, file: &Fingerprint) -> Result<Settled, Error> {
        let history = self.load()?;
        let verdict = history.judge(claim, file);
        let replaced = history.replaced(&claim.name, file);
        let settled = Settled { verdict, replaced };
        if !verdict.is_failure() {
            self.keep(history, (claim, file, settled.replaced.as_deref()))?;
        }
        Ok(settled)
    }

    // WHY: only if the name is still held to these very bytes, and not to an older, other file
    pub(crate) fn forget(&self, name: &str, file: &Fingerprint) -> Result<(), Error> {
        let mut history = self.load()?;
        let held = |name: &Name| history.replaced(name, file).is_none();
        let Some(name) = Name::new(name).filter(held) else { return Ok(()) };
        history.forget(&name);
        self.save(&history)
    }

    fn keep(&self, mut history: History, seen: Kept<'_>) -> Result<(), Error> {
        let (claim, file, replaced) = seen;
        if let Some(old) = replaced {
            self.log([old, &file.hex(Algorithm::Sha256)], &claim.name)?;
        }
        history.remember(claim.name.clone(), file);
        self.save(&history)
    }

    fn log(&self, [old, new]: [&str; 2], name: &Name) -> Result<(), Error> {
        let line = format!("{}\taccepted\t{old}\t{new}\t{}\n", clock::seconds(), name.text());
        let place = beside(&self.place, ".log");
        append(&place, &line)
    }

    pub(crate) fn load(&self) -> Result<History, Error> {
        let text = text_or_empty(&self.place)?;
        History::parse(&text)
            .map_err(|bad| Error::DamagedHistory { path: self.place.clone(), line: bad.0 })
    }

    pub(crate) fn save(&self, history: &History) -> Result<(), Error> {
        kept(&self.place, &history.to_text(), LARGEST_KEPT)
    }
}

fn beside(place: &Path, suffix: &str) -> PathBuf {
    let mut name = place.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

pub(crate) fn append(place: &Path, line: &str) -> Result<(), Error> {
    appended(place, line).map_err(Error::at(place))
}

fn appended(place: &Path, line: &str) -> io::Result<()> {
    let mut file = File::options().create(true).append(true).open(place)?;
    file.write_all(line.as_bytes())?;
    file.sync_all()
}

pub(crate) fn text_or_empty(place: &Path) -> Result<String, Error> {
    or_empty(place, held::text(place, LARGEST_KEPT))
}

pub(crate) fn bytes_or_empty(place: &Path) -> Result<Vec<u8>, Error> {
    or_empty(place, held::bytes(place, LARGEST_KEPT))
}

fn or_empty<T: Default>(place: &Path, read: io::Result<T>) -> Result<T, Error> {
    match read {
        Ok(found) => Ok(found),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(Error::at(place)(error)),
    }
}

pub(crate) fn opened(place: &Path) -> Result<File, Error> {
    lock_file(place).map_err(Error::at(place))
}

pub(crate) fn locked(place: &Path, limit: Duration) -> Result<File, Error> {
    let lock = lock_file(&beside(place, ".lock")).map_err(Error::at(place))?;
    let until = clock::Deadline::after(limit);
    while !taken(&lock).map_err(Error::at(place))? {
        if until.passed() || !clock::pause(POLL) {
            return Err(Error::Busy(place.to_owned()));
        }
    }
    Ok(lock)
}

fn taken(lock: &File) -> io::Result<bool> {
    match lock.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

// WHY: what could not be read back would stop every later run
pub(crate) fn kept(place: &Path, text: &str, most: u64) -> Result<(), Error> {
    if u64::try_from(text.len()).map_or(true, |length| length > most) {
        return Err(Error::Full { path: place.to_owned(), most });
    }
    replace(place, text).map_err(Error::at(place))
}

fn lock_file(place: &Path) -> io::Result<File> {
    if let Some(folder) = place.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        fs::create_dir_all(folder)?;
    }
    File::options().create(true).read(true).append(true).open(place)
}

pub(crate) fn replace(place: &Path, text: &str) -> io::Result<()> {
    let fresh = beside(place, ".new");
    let mut file = File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(fresh, place)
}
