use std::io;
use std::path::{Path, PathBuf};

mod usage;
pub use usage::Usage;

#[doc = include_str!("../docs/api/unreadable.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Unreadable {
    #[doc = include_str!("../docs/errors/not_text_line.md")]
    #[error("not text")]
    NotText,
    #[doc = include_str!("../docs/errors/line_line.md")]
    #[error("line {0} is not a checksum")]
    Line(usize),
}

#[doc = include_str!("../docs/api/error.md")]
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[doc = include_str!("../docs/errors/usage.md")]
    #[error(transparent)]
    Usage(#[from] Usage),
    #[doc = include_str!("../docs/errors/at.md")]
    #[error("{}: {source}", path.display())]
    At {
        #[doc = include_str!("../docs/errors/at_path.md")]
        path: PathBuf,
        #[doc = include_str!("../docs/errors/at_source.md")]
        source: io::Error,
    },
    #[doc = include_str!("../docs/errors/not_text.md")]
    #[error("{}: not text", .0.display())]
    NotText(PathBuf),
    #[doc = include_str!("../docs/errors/no_folder.md")]
    #[error("{}: no such folder", .0.display())]
    NoFolder(PathBuf),
    #[doc = include_str!("../docs/errors/no_history_place.md")]
    #[error("no home folder for the history: give --history")]
    NoHistoryPlace,
    #[doc = include_str!("../docs/errors/no_startup_place.md")]
    #[error("no home folder for the startup entry")]
    NoStartupPlace,
    #[doc = include_str!("../docs/errors/no_browser_place.md")]
    #[error("no home folder for the browser")]
    NoBrowserPlace,
    #[doc = include_str!("../docs/errors/no_icon_place.md")]
    #[error("no home folder for the icons")]
    NoIconPlace,
    #[doc = include_str!("../docs/errors/no_menu_place.md")]
    #[error("no home folder for the right-click menu")]
    NoMenuPlace,
    #[doc = include_str!("../docs/errors/damaged_history.md")]
    #[error("{}: line {line} of the history is damaged", path.display())]
    DamagedHistory {
        #[doc = include_str!("../docs/errors/damaged_history_path.md")]
        path: PathBuf,
        #[doc = include_str!("../docs/errors/damaged_history_line.md")]
        line: usize,
    },
    #[doc = include_str!("../docs/errors/damaged_log.md")]
    #[error("{}: line {line} of the log is damaged", path.display())]
    DamagedLog {
        #[doc = include_str!("../docs/errors/damaged_log_path.md")]
        path: PathBuf,
        #[doc = include_str!("../docs/errors/damaged_log_line.md")]
        line: usize,
    },
    #[doc = include_str!("../docs/errors/damaged_settings.md")]
    #[error("{}: the settings are not understood", .0.display())]
    DamagedSettings(PathBuf),
    #[doc = include_str!("../docs/errors/busy.md")]
    #[error("{}: in use by another run for too long", .0.display())]
    Busy(PathBuf),
    #[doc = include_str!("../docs/errors/full.md")]
    #[error("{}: would grow past {most} bytes, so it is left as it was", path.display())]
    Full {
        #[doc = include_str!("../docs/errors/full_path.md")]
        path: PathBuf,
        #[doc = include_str!("../docs/errors/full_most.md")]
        most: u64,
    },
    #[doc = include_str!("../docs/errors/no_name.md")]
    #[error("the file has no usable name: give one with --name")]
    NoName,
    #[doc = include_str!("../docs/errors/list.md")]
    #[error("{}: {why}", path.display())]
    List {
        #[doc = include_str!("../docs/errors/list_path.md")]
        path: PathBuf,
        #[doc = include_str!("../docs/errors/list_why.md")]
        why: Unreadable,
    },
    #[doc = include_str!("../docs/errors/too_many_lists.md")]
    #[error("over {0} checksum lists beside the file: move some of them away")]
    TooManyLists(usize),
    #[doc = include_str!("../docs/errors/not_https.md")]
    #[error("not a plain https:// address")]
    NotHttps,
    #[doc = include_str!("../docs/errors/too_many_redirects.md")]
    #[error("too many redirects")]
    TooManyRedirects,
    #[doc = include_str!("../docs/errors/not_public.md")]
    #[error("{0} is not on the public internet")]
    NotPublic(String),
    #[doc = include_str!("../docs/errors/unresolved.md")]
    #[error("{host} cannot be resolved: {source}")]
    Unresolved {
        #[doc = include_str!("../docs/errors/unresolved_host.md")]
        host: String,
        #[doc = include_str!("../docs/errors/unresolved_source.md")]
        source: io::Error,
    },
    #[doc = include_str!("../docs/errors/curl_not_run.md")]
    #[error("curl could not be run: {0}")]
    CurlNotRun(#[source] io::Error),
    #[doc = include_str!("../docs/errors/curl.md")]
    #[error("{0}")]
    Curl(String),
    #[doc = include_str!("../docs/errors/curl_silent.md")]
    #[error("curl said nothing")]
    CurlSilent,
    #[doc = include_str!("../docs/errors/answered.md")]
    #[error("the server answered {0}")]
    Answered(String),
    #[doc = include_str!("../docs/errors/no_signature.md")]
    #[error("no signature for this key was found beside the file")]
    NoSignature,
    #[doc = include_str!("../docs/errors/signature.md")]
    #[error("the signature: {0}")]
    Signature(String),
    #[doc = include_str!("../docs/errors/key.md")]
    #[error("the key: {0}")]
    Key(String),
    #[doc = include_str!("../docs/errors/minisign_not_text.md")]
    #[error("a Minisign file is not text")]
    MinisignNotText,
    #[doc = include_str!("../docs/errors/not_open_pgp.md")]
    #[error("the key is not a readable OpenPGP key")]
    NotOpenPgp,
    #[doc = include_str!("../docs/errors/temporary_folder.md")]
    #[error("a temporary folder: {0}")]
    TemporaryFolder(#[source] io::Error),
    #[doc = include_str!("../docs/errors/temporary_file.md")]
    #[error("a temporary file: {0}")]
    TemporaryFile(#[source] io::Error),
    #[doc = include_str!("../docs/errors/no_gpgv.md")]
    #[error("gpgv (install GnuPG): {0}")]
    NoGpgv(#[source] io::Error),
    #[doc = include_str!("../docs/errors/gpgv.md")]
    #[error("gpgv: {0}")]
    Gpgv(#[source] io::Error),
    #[doc = include_str!("../docs/errors/no_gpg.md")]
    #[error("gpg (install GnuPG): {0}")]
    NoGpg(#[source] io::Error),
    #[doc = include_str!("../docs/errors/signed_data.md")]
    #[error("the signed data: {0}")]
    SignedData(#[source] io::Error),
    #[doc = include_str!("../docs/errors/nothing_to_watch.md")]
    #[error("no such folder to watch: check the folders on the settings page, or give --folder")]
    NothingToWatch,
    #[doc = include_str!("../docs/errors/already_watching.md")]
    #[error("a watcher is already running")]
    AlreadyWatching,
    #[doc = include_str!("../docs/errors/unquotable.md")]
    #[error("a path cannot be quoted in a startup entry")]
    Unquotable,
    #[doc = include_str!("../docs/errors/reg_not_run.md")]
    #[error("reg could not be run: {0}")]
    RegNotRun(#[source] io::Error),
    #[doc = include_str!("../docs/errors/reg_failed.md")]
    #[error("reg failed")]
    RegFailed,
    #[doc = include_str!("../docs/errors/no_helper.md")]
    #[error("{}: the browser helper is not there", .0.display())]
    NoHelper(PathBuf),
    #[doc = include_str!("../docs/errors/random.md")]
    #[error("no secret for the settings page: {0}")]
    Random(String),
    #[doc = include_str!("../docs/errors/listen.md")]
    #[error("the settings page cannot be served: {0}")]
    Listen(#[source] io::Error),
    #[doc = include_str!("../docs/errors/program.md")]
    #[error("this program is not found: {0}")]
    Program(#[source] io::Error),
}

impl Error {
    pub(crate) fn at(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_owned();
        |source| Self::At { path, source }
    }
}
