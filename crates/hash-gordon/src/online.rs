use std::path::Path;
use std::process::Command;

use hash_gordon_core::{Fingerprint, Found, Query, Source, queries};

pub(crate) type Fetch<'a> = &'a dyn Fn(&str) -> Result<Option<String>, String>;

pub(crate) fn ask(
    url: Option<&Path>,
    file: &Fingerprint,
    fetch: Fetch<'_>,
) -> Result<Vec<Source>, String> {
    let url = url.map(secure).transpose()?;
    Ok(queries(url, file).iter().map(|query| answered(query, fetch)).collect())
}

fn secure(url: &Path) -> Result<&str, String> {
    let secure = url.to_str().filter(|url| url.starts_with("https://"));
    secure.ok_or_else(|| "--url wants an https:// address".to_owned())
}

fn answered(query: &Query, fetch: Fetch<'_>) -> Source {
    let found =
        fetch(&query.url).map_or_else(Found::Unavailable, |body| query.answer(body.as_deref()));
    Source { label: query.label(), origin: query.origin(), signed: false, found }
}

#[doc = include_str!("../docs/api/web.md")]
pub fn web(url: &str) -> Result<Option<String>, String> {
    fetched(Command::new("curl"), url)
}

pub(crate) fn fetched(mut curl: Command, url: &str) -> Result<Option<String>, String> {
    curl.args(["--silent", "--show-error", "--location", "--globoff", "--proto", "=https"]);
    curl.args(["--max-time", "20", "--max-filesize", "16000000", "--user-agent", "hash-gordon"]);
    curl.args(["--write-out", "\n%{http_code}", "--url", url]);
    let done = curl.output().map_err(|error| format!("curl could not be run: {error}"))?;
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).trim().to_owned());
    }
    page(&String::from_utf8_lossy(&done.stdout))
}

fn page(said: &str) -> Result<Option<String>, String> {
    match said.rsplit_once('\n') {
        Some((body, "200")) => Ok(Some(body.to_owned())),
        Some((_, "404")) => Ok(None),
        Some((_, status)) => Err(format!("the server answered {status}")),
        None => Err("curl said nothing".to_owned()),
    }
}
