use std::net::{IpAddr, ToSocketAddrs as _};
use std::path::Path;
use std::process::{Command, Output};
use std::thread::{self, ScopedJoinHandle};

use hash_gordon_core::{Fingerprint, Found, Query, Source, Target, public, queries};

use crate::Request;
use crate::desktop::quiet;
use crate::{Error, Usage};

const REDIRECTS: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Body(String),
    Missing,
    Moved(String),
}

pub(crate) type LookUp<'a> = &'a dyn Fn(&Target) -> Result<Vec<IpAddr>, Error>;
type Get<'a> = &'a dyn Fn(&str, &str) -> Result<Page, Error>;

pub(crate) type Fetch<'a> = &'a (dyn Fn(&str) -> Result<Option<String>, Error> + Sync);

pub(crate) fn permitted(wanted: &Request) -> Result<(), Error> {
    let Some(url) = wanted.url.as_deref() else { return Ok(()) };
    wanted
        .online
        .then_some(())
        .ok_or_else(|| Error::from(Usage::UrlWithoutOnline))
        .and_then(|()| plain(url))
}

fn plain(url: &Path) -> Result<(), Error> {
    url.to_str().and_then(Target::read).map(drop).ok_or_else(|| Usage::UrlNotPlain.into())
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
    let unavailable = |why: Error| Found::Unavailable(why.to_string());
    let found = fetch(&query.url).map_or_else(unavailable, |body| query.answer(body.as_deref()));
    Source { label: query.label(), origin: query.origin(), signed: false, found }
}

#[doc = include_str!("../docs/api/web.md")]
pub(crate) fn web(url: &str) -> Result<Option<String>, Error> {
    followed(url, &look_up, &|url, pin| fetched(Command::new("curl"), url, pin))
}

pub(crate) fn followed(
    start: &str,
    look_up: LookUp<'_>,
    get: Get<'_>,
) -> Result<Option<String>, Error> {
    let mut url = start.to_owned();
    for _ in 0..=REDIRECTS {
        match get(&url, &pinned(&url, look_up)?)? {
            Page::Moved(next) => url = next,
            page => return Ok(page.body()),
        }
    }
    Err(Error::TooManyRedirects)
}

impl Page {
    fn body(self) -> Option<String> {
        match self {
            Self::Body(body) => Some(body),
            Self::Missing | Self::Moved(_) => None,
        }
    }
}

fn pinned(url: &str, look_up: LookUp<'_>) -> Result<String, Error> {
    let target = Target::read(url).ok_or(Error::NotHttps)?;
    let found = look_up(&target)?;
    let open = !found.is_empty() && found.iter().all(|address| public(*address));
    let closed = || Error::NotPublic(target.host.clone());
    open.then(|| resolve_entry(&target, &found)).ok_or_else(closed)
}

fn resolve_entry(target: &Target, found: &[IpAddr]) -> String {
    let written: Vec<String> = found.iter().map(ToString::to_string).collect();
    format!("{}:{}:{}", target.host, target.port, written.join(","))
}

pub(crate) fn look_up(target: &Target) -> Result<Vec<IpAddr>, Error> {
    let found = (target.host.as_str(), target.port).to_socket_addrs();
    let unresolved = |source| Error::Unresolved { host: target.host.clone(), source };
    let found = found.map_err(unresolved)?;
    Ok(found.map(|socket| socket.ip()).collect())
}

pub(crate) fn fetched(mut curl: Command, url: &str, pin: &str) -> Result<Page, Error> {
    curl.args(["-q", "--silent", "--show-error", "--globoff", "--proto", "=https"]);
    curl.args(["--max-time", "20", "--max-filesize", "16000000", "--user-agent", "hash-gordon"]);
    curl.args(["--write-out", "\n%{http_code} %{redirect_url}", "--resolve", pin, "--url", url]);
    let done = ran(&mut curl)?;
    if !done.status.success() {
        return Err(Error::Curl(String::from_utf8_lossy(&done.stderr).trim().to_owned()));
    }
    page(&String::from_utf8_lossy(&done.stdout))
}

fn ran(curl: &mut Command) -> Result<Output, Error> {
    quiet(curl).output().map_err(Error::CurlNotRun)
}

fn page(said: &str) -> Result<Page, Error> {
    let (body, last) = said.rsplit_once('\n').ok_or(Error::CurlSilent)?;
    let (status, next) = last.split_once(' ').unwrap_or((last, ""));
    match status {
        "200" => Ok(Page::Body(body.to_owned())),
        "404" => Ok(Page::Missing),
        _ if redirects(status, next) => Ok(Page::Moved(next.to_owned())),
        _ => Err(Error::Answered(status.to_owned())),
    }
}

fn redirects(status: &str, next: &str) -> bool {
    matches!(status, "301" | "302" | "303" | "307" | "308") && !next.is_empty()
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
