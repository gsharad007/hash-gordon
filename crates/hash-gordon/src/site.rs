use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hash_gordon_core::{Head, Page, Record, Settings, Submitted};

use crate::Error;
use crate::autostart::text;
use crate::places::places;
use crate::watch::names::shown;
use crate::watch_args::Watching;
use crate::{autostart, files, plan};

const LARGEST_HEAD: u64 = 16 << 10;
const LARGEST_BODY: usize = 64 << 10;
const PATIENCE: Duration = Duration::from_secs(5);
const RECENT: usize = 30;

pub(crate) type OwnedEnv = Box<dyn Fn(&str) -> Option<OsString> + Send>;

pub(crate) struct Site {
    pub(crate) wanted: Watching,
    pub(crate) history: PathBuf,
    pub(crate) program: PathBuf,
    pub(crate) env: OwnedEnv,
    pub(crate) host: String,
    pub(crate) secret: String,
}

pub(crate) fn serve(listener: &TcpListener, site: &Site) {
    for stream in listener.incoming() {
        // WHY: a connection that fails, or a browser that hangs up, is nothing to stop for
        drop(stream.and_then(|stream| site.answer(&stream)));
    }
}

impl Site {
    fn answer(&self, stream: &TcpStream) -> io::Result<()> {
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_write_timeout(Some(PATIENCE))?;
        let mut reader = BufReader::new(stream);
        let (status, page) = self.respond(&mut reader)?;
        send(stream, status, &page)
    }

    fn respond(&self, reader: &mut dyn BufRead) -> io::Result<(&'static str, String)> {
        let head = Head::read(&head_text(reader)?);
        let Some(head) = head.filter(|head| head.allows(&self.host, &self.secret)) else {
            return Ok(("403 Forbidden", "not yours".to_owned()));
        };
        let said = if head.method == "POST" { self.submitted(reader, head.length)? } else { "" };
        Ok(("200 OK", self.page(said)))
    }

    fn submitted(&self, reader: &mut dyn BufRead, length: usize) -> io::Result<&'static str> {
        let form = sent(reader, length)?.and_then(|body| Submitted::read(&body));
        let saved = form.map(|form| self.apply(&form));
        Ok(match saved {
            Some(Ok(())) => "Saved.",
            _ => "Not saved.",
        })
    }

    fn apply(&self, form: &Submitted) -> Result<(), Error> {
        plan::save(&self.history, &form.settings)?;
        if form.autostart {
            autostart::enable(&self.words()?, &*self.env).map(drop)
        } else {
            autostart::disable(&*self.env).map(drop)
        }
    }

    pub(crate) fn words(&self) -> Result<Vec<String>, Error> {
        let words = [&self.program, Path::new("--history"), &self.history];
        words.into_iter().map(text).collect()
    }

    fn page(&self, said: &str) -> String {
        let (settings, trouble) = match plan::load(&self.history) {
            Ok(settings) => (settings, String::new()),
            Err(why) => (Settings::default(), why.to_string()),
        };
        let said = if trouble.is_empty() { said } else { &trouble };
        self.shown(&settings, said)
    }

    fn shown(&self, settings: &Settings, said: &str) -> String {
        let shown = |(app, folder): (String, PathBuf)| (app, folder.display().to_string());
        let watching = plan::planned(&self.wanted, &self.history);
        let watching = watching.unwrap_or_else(|_| settings.clone());
        let watched: Vec<_> = places(&watching, &*self.env).into_iter().map(shown).collect();
        let recent = recent(&self.history.with_file_name("watch.tsv"));
        let autostart = autostart::enabled(&*self.env);
        Page { settings, watched: &watched, recent: &recent, autostart, said }.html()
    }
}

// WHY: a form over the limit is refused whole, never saved cut short
fn sent(reader: &mut dyn BufRead, length: usize) -> io::Result<Option<String>> {
    if length > LARGEST_BODY {
        return Ok(None);
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    // WHY: a form that is not text is not one of ours, and is refused
    Ok(String::from_utf8(body).ok())
}

fn recent(log: &Path) -> Vec<String> {
    let failed = |why: Error| vec![format!("ERROR: {why}")];
    files::text_or_empty(log).map_or_else(failed, |text| lines(&text))
}

fn lines(text: &str) -> Vec<String> {
    let lines = text.split_inclusive('\n').rev().filter_map(Record::read).take(RECENT);
    lines.map(|record| format!("{:<13}{}", record.word, shown(&record.stamp.path))).collect()
}

fn head_text(reader: &mut dyn BufRead) -> io::Result<String> {
    let mut limited = reader.take(LARGEST_HEAD);
    let mut head = String::new();
    while limited.read_line(&mut head)? > 0 && !head.ends_with("\r\n\r\n") {}
    Ok(head)
}

const POLICY: &str = "Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; \
frame-ancestors 'none'\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close";

fn send(mut stream: &TcpStream, status: &str, page: &str) -> io::Result<()> {
    let length = page.len();
    let kind = "Content-Type: text/html; charset=utf-8";
    write!(stream, "HTTP/1.1 {status}\r\n{kind}\r\nContent-Length: {length}\r\n")?;
    write!(stream, "{POLICY}\r\n\r\n{page}")?;
    stream.flush()
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests;
