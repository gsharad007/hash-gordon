use std::ffi::OsString;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crate::Error;
use crate::Event;
use crate::autostart::text;
use crate::site::{self, Site};
use crate::watch::SCAN_ASKED;
use crate::watch_args::{Watching, watching};
use crate::{Outside, Report, autostart, files, plan, run};

#[doc = include_str!("../docs/api/desk.md")]
#[derive(Clone, Debug)]
pub struct Desk {
    #[doc = include_str!("../docs/api/desk_history.md")]
    pub history: PathBuf,
    #[doc = include_str!("../docs/api/desk_program.md")]
    pub program: PathBuf,
    #[doc = include_str!("../docs/api/desk_page.md")]
    pub page: String,
}

impl Desk {
    #[doc = include_str!("../docs/api/desk_open.md")]
    pub fn open(args: &[OsString], program: &Path) -> Result<Self, Error> {
        let wanted = watching(args)?;
        let env = |name: &str| std::env::var_os(name);
        let history = files::history_place(wanted.history.as_deref(), &env)?;
        let page = served(wanted, &history, program)?;
        Ok(Self { history, program: program.to_owned(), page })
    }

    // WHY: damaged settings read as not paused here, and the watcher reports the damage
    #[doc = include_str!("../docs/api/desk_paused.md")]
    #[must_use]
    pub fn paused(&self) -> bool {
        plan::load(&self.history).is_ok_and(|settings| settings.paused)
    }

    #[doc = include_str!("../docs/api/desk_autostarts.md")]
    #[must_use]
    pub fn autostarts(&self, env: &dyn Fn(&str) -> Option<OsString>) -> bool {
        autostart::enabled(env)
    }
}

fn secret() -> Result<String, Error> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| Error::Random(error.to_string()))?;
    Ok(format!("{:032x}", u128::from_ne_bytes(bytes)))
}

fn served(wanted: Watching, history: &Path, program: &Path) -> Result<String, Error> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(Error::Listen)?;
    let site = site_of(&listener, wanted, (history, program))?;
    let page = format!("http://{}/{}", site.host, site.secret);
    thread::spawn(move || site::serve(&listener, &site));
    Ok(page)
}

fn site_of(
    listener: &TcpListener,
    wanted: Watching,
    (history, program): (&Path, &Path),
) -> Result<Site, Error> {
    let host = listener.local_addr().map_err(Error::Listen)?.to_string();
    let env = Box::new(|name: &str| std::env::var_os(name));
    let (history, program) = (history.to_owned(), program.to_owned());
    Ok(Site { wanted, history, program, env, host, secret: secret()? })
}

struct Attendant<'a> {
    desk: &'a Desk,
    events: &'a Receiver<Event>,
    env: &'a dyn Fn(&str) -> Option<OsString>,
    alert: &'a dyn Fn(&str),
    open: &'a dyn Fn(&str),
    changed: &'a dyn Fn(),
}

impl Attendant<'_> {
    fn wait(&self, how_long: Duration) -> bool {
        match self.events.recv_timeout(how_long) {
            Ok(Event::Quit) | Err(RecvTimeoutError::Disconnected) => false,
            Ok(event) => self.heard(event),
            Err(RecvTimeoutError::Timeout) => true,
        }
    }

    fn heard(&self, event: Event) -> bool {
        self.act(event);
        (self.changed)();
        true
    }

    fn act(&self, event: Event) {
        match event {
            Event::Settings => (self.open)(&self.desk.page),
            Event::Log => (self.open)(&self.log()),
            Event::Pause => self.told(self.flip_pause()),
            Event::Autostart => self.told(self.flip_autostart()),
            Event::Scan => self.told(self.ask_for_a_scan()),
            Event::Quit => {}
        }
    }

    fn log(&self) -> String {
        self.desk.history.with_file_name("watch.tsv").display().to_string()
    }

    // WHY: a choice from the menu has nowhere else to say that it did not take
    fn told(&self, done: Result<(), Error>) {
        if let Err(why) = done {
            (self.alert)(&format!("ERROR: {why}"));
        }
    }

    // WHY: the watcher runs between these clicks, and takes what is left beside its history
    fn ask_for_a_scan(&self) -> Result<(), Error> {
        let asked = self.desk.history.with_file_name(SCAN_ASKED);
        files::replace(&asked, "").map_err(Error::at(&asked))?;
        if self.desk.paused() {
            (self.alert)("PAUSED: the scan of all downloads starts when you resume");
        }
        Ok(())
    }

    fn flip_pause(&self) -> Result<(), Error> {
        let mut settings = plan::load(&self.desk.history)?;
        settings.paused = !settings.paused;
        plan::save(&self.desk.history, &settings)
    }

    fn flip_autostart(&self) -> Result<(), Error> {
        if autostart::enabled(self.env) {
            return autostart::disable(self.env).map(drop);
        }
        let words = [&self.desk.program, Path::new("--history"), &self.desk.history];
        let words: Result<Vec<String>, Error> = words.into_iter().map(text).collect();
        autostart::enable(&words?, self.env).map(drop)
    }
}

#[doc = include_str!("../docs/api/tray_hooks.md")]
pub struct Hooks<'a> {
    #[doc = include_str!("../docs/api/hooks_open.md")]
    pub open: &'a dyn Fn(&str),
    #[doc = include_str!("../docs/api/hooks_changed.md")]
    pub changed: &'a dyn Fn(),
}

#[doc = include_str!("../docs/api/attend.md")]
#[must_use]
pub fn attend(
    (desk, events): (&Desk, &Receiver<Event>),
    args: &[OsString],
    (outside, hooks): (&Outside<'_>, &Hooks<'_>),
) -> Report {
    let Hooks { open, changed } = *hooks;
    let (env, alert) = (outside.env, outside.alert);
    let attendant = Attendant { desk, events, env, alert, open, changed };
    let pause = |how_long| attendant.wait(how_long);
    let args: Vec<OsString> = std::iter::once("watch".into()).chain(args.to_vec()).collect();
    run(&args, &Outside { pause: &pause, ..*outside })
}
