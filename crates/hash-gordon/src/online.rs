use std::net::{IpAddr, ToSocketAddrs as _};
use std::path::Path;
use std::process::{Command, Output};
use std::thread::{self, ScopedJoinHandle};

use hash_gordon_core::{Fingerprint, Found, Query, Source, Target, public, queries};

use crate::Request;
use crate::desktop::quiet;

const REDIRECTS: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Body(String),
    Missing,
    Moved(String),
}

pub(crate) type LookUp<'a> = &'a dyn Fn(&Target) -> Result<Vec<IpAddr>, String>;
type Get<'a> = &'a dyn Fn(&str, &str) -> Result<Page, String>;

pub(crate) type Fetch<'a> = &'a (dyn Fn(&str) -> Result<Option<String>, String> + Sync);

pub(crate) fn permitted(wanted: &Request) -> Result<(), String> {
    let Some(url) = wanted.url.as_deref() else { return Ok(()) };
    let unused = || "--url is only used with --online".to_owned();
    wanted.online.then_some(()).ok_or_else(unused).and_then(|()| plain(url))
}

fn plain(url: &Path) -> Result<(), String> {
    let refused = "--url wants a plain https:// address, with no user name or password";
    url.to_str().and_then(Target::read).map(drop).ok_or_else(|| refused.to_owned())
}

pub(crate) fn ask(url: Option<&Path>, file: &Fingerprint, fetch: Fetch<'_>) -> Vec<Source> {
    let url = url.and_then(Path::to_str);
    together(&queries(url, file), fetch)
}

// WHY: each source is a different server, so waiting for one would only delay the rest
fn together(queries: &[Query], fetch: Fetch<'_>) -> Vec<Source> {
    thread::scope(|scope| {
        let asked = queries.iter().map(|query| scope.spawn(move || answered(query, fetch)));
        all(asked.collect())
    })
}

// WHY: all are started before any is waited for, which one lazy chain would not do
fn all(asked: Vec<ScopedJoinHandle<'_, Source>>) -> Vec<Source> {
    asked.into_iter().map(finished).collect()
}

fn finished(asked: ScopedJoinHandle<'_, Source>) -> Source {
    asked.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

fn answered(query: &Query, fetch: Fetch<'_>) -> Source {
    let found =
        fetch(&query.url).map_or_else(Found::Unavailable, |body| query.answer(body.as_deref()));
    Source { label: query.label(), origin: query.origin(), signed: false, found }
}

#[doc = include_str!("../docs/api/web.md")]
pub(crate) fn web(url: &str) -> Result<Option<String>, String> {
    followed(url, &look_up, &|url, pin| fetched(Command::new("curl"), url, pin))
}

pub(crate) fn followed(
    start: &str,
    look_up: LookUp<'_>,
    get: Get<'_>,
) -> Result<Option<String>, String> {
    let mut url = start.to_owned();
    for _ in 0..=REDIRECTS {
        match get(&url, &pinned(&url, look_up)?)? {
            Page::Moved(next) => url = next,
            page => return Ok(page.body()),
        }
    }
    Err("too many redirects".to_owned())
}

impl Page {
    fn body(self) -> Option<String> {
        match self {
            Self::Body(body) => Some(body),
            Self::Missing | Self::Moved(_) => None,
        }
    }
}

fn pinned(url: &str, look_up: LookUp<'_>) -> Result<String, String> {
    let target = Target::read(url).ok_or("not a plain https:// address")?;
    let found = look_up(&target)?;
    let open = !found.is_empty() && found.iter().all(|address| public(*address));
    let closed = || format!("{} is not on the public internet", target.host);
    open.then(|| resolve_entry(&target, &found)).ok_or_else(closed)
}

fn resolve_entry(target: &Target, found: &[IpAddr]) -> String {
    let written: Vec<String> = found.iter().map(ToString::to_string).collect();
    format!("{}:{}:{}", target.host, target.port, written.join(","))
}

pub(crate) fn look_up(target: &Target) -> Result<Vec<IpAddr>, String> {
    let found = (target.host.as_str(), target.port).to_socket_addrs();
    let found = found.map_err(|error| format!("{} cannot be resolved: {error}", target.host))?;
    Ok(found.map(|socket| socket.ip()).collect())
}

pub(crate) fn fetched(mut curl: Command, url: &str, pin: &str) -> Result<Page, String> {
    curl.args(["-q", "--silent", "--show-error", "--globoff", "--proto", "=https"]);
    curl.args(["--max-time", "20", "--max-filesize", "16000000", "--user-agent", "hash-gordon"]);
    curl.args(["--write-out", "\n%{http_code} %{redirect_url}", "--resolve", pin, "--url", url]);
    let done = ran(&mut curl)?;
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).trim().to_owned());
    }
    page(&String::from_utf8_lossy(&done.stdout))
}

fn ran(curl: &mut Command) -> Result<Output, String> {
    quiet(curl).output().map_err(|error| format!("curl could not be run: {error}"))
}

fn page(said: &str) -> Result<Page, String> {
    let (body, last) = said.rsplit_once('\n').ok_or("curl said nothing")?;
    let (status, next) = last.split_once(' ').unwrap_or((last, ""));
    match status {
        "200" => Ok(Page::Body(body.to_owned())),
        "404" => Ok(Page::Missing),
        _ if redirects(status, next) => Ok(Page::Moved(next.to_owned())),
        _ => Err(format!("the server answered {status}")),
    }
}

fn redirects(status: &str, next: &str) -> bool {
    matches!(status, "301" | "302" | "303" | "307" | "308") && !next.is_empty()
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
