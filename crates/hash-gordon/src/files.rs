use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use hash_gordon_core::{Claim, Fingerprint, Hasher, History, Verdict};

pub(crate) fn fingerprint(path: &Path) -> Result<Fingerprint, String> {
    read_through(path).map_err(|error| told(path, &error))
}

fn read_through(path: &Path) -> io::Result<Fingerprint> {
    let mut file = File::open(path)?;
    let mut hasher = Hasher::default();
    let mut piece = vec![0; 64 * 1024];
    while let read @ 1.. = file.read(&mut piece)? {
        hasher.update(piece.get(..read).unwrap_or_default());
    }
    Ok(hasher.finish())
}

pub(crate) fn text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| told(path, &error))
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

pub(crate) struct Store {
    place: PathBuf,
    _lock: File,
}

impl Store {
    pub(crate) fn open(place: PathBuf) -> Result<Self, String> {
        let lock = locked(&place).map_err(|error| told(&place, &error))?;
        Ok(Self { place, _lock: lock })
    }

    pub(crate) fn settle(&self, claim: &Claim, file: &Fingerprint) -> Result<Verdict, String> {
        let mut history = self.load()?;
        let verdict = history.judge(claim, file);
        if !verdict.is_failure() {
            history.remember(claim.name.clone(), file);
            self.save(&history)?;
        }
        Ok(verdict)
    }

    pub(crate) fn load(&self) -> Result<History, String> {
        let text = match fs::read_to_string(&self.place) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(told(&self.place, &error)),
        };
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

fn locked(place: &Path) -> io::Result<File> {
    if let Some(folder) = place.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        fs::create_dir_all(folder)?;
    }
    let lock = File::options().create(true).read(true).append(true).open(beside(place, ".lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn replace(place: &Path, text: &str) -> io::Result<()> {
    let fresh = beside(place, ".new");
    let mut file = File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(fresh, place)
}
