use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::{Algorithm, Fingerprint, Kind, Query};

#[doc = include_str!("../docs/api/queries.md")]
#[must_use]
pub fn queries(url: Option<&str>, file: &Fingerprint) -> Vec<Query> {
    let published = url.and_then(Address::read).map(|address| address.queries());
    known(file).into_iter().chain(published.into_iter().flatten()).collect()
}

// WHY: these are asked by the hash alone, so they need no address
fn known(file: &Fingerprint) -> [Query; 3] {
    let sha256 = file.hex(Algorithm::Sha256);
    let circl = ["https://hashlookup.circl.lu/lookup/sha256/", &sha256];
    let circl = Query { url: circl.concat(), kind: Kind::Circl };
    [circl, packaged(file, sha256.clone()), archived(&sha256)]
}

fn packaged(file: &Fingerprint, sha256: String) -> Query {
    let start = "https://api.deps.dev/v3/query?hash.type=SHA256&hash.value=";
    let url = [start, &escaped_base64(file.value(Algorithm::Sha256))].concat();
    Query { url, kind: Kind::DepsDev(sha256) }
}

// WHY: three of the characters of base64 mean something else in a query
fn escaped_base64(bytes: &[u8]) -> String {
    let encoded = STANDARD.encode(bytes);
    encoded.replace('+', "%2B").replace('/', "%2F").replace('=', "%3D")
}

fn archived(sha256: &str) -> Query {
    let url = ["https://archive.softwareheritage.org/api/1/content/sha256:", sha256, "/"];
    Query { url: url.concat(), kind: Kind::SoftwareHeritage }
}

struct Address<'a> {
    host: &'a str,
    path: Vec<&'a str>,
    whole: &'a str,
}

impl<'a> Address<'a> {
    fn read(url: &'a str) -> Option<Self> {
        let whole = url.split(['?', '#']).next()?;
        let mut path = whole.strip_prefix("https://")?.split('/');
        let host = path.next()?;
        Some(Self { host, path: path.collect(), whole })
    }

    fn queries(&self) -> Vec<Query> {
        let file = self.path.last().copied().filter(|file| !file.is_empty());
        let Some(file) = file else { return Vec::new() };
        let registry = self.registry(file);
        registry.map_or_else(|| self.siblings(file), |query| vec![query])
    }

    fn registry(&self, file: &str) -> Option<Query> {
        match self.host {
            "files.pythonhosted.org" => from_pypi(file),
            "registry.npmjs.org" => from_npm(&self.path),
            "static.crates.io" | "crates.io" => from_crates(&self.path),
            "github.com" => from_github(&self.path),
            _ => None,
        }
    }

    fn siblings(&self, file: &str) -> Vec<Query> {
        let folder = self.whole.strip_suffix(file).unwrap_or(self.whole);
        let own = |end| [self.whole, end].concat();
        let shared = |list| [folder, list].concat();
        let urls = [own(".sha256"), own(".sha512"), shared("SHA256SUMS"), shared("SHA512SUMS")];
        let kind = || Kind::List(file.to_owned());
        urls.into_iter().map(|url| Query { url, kind: kind() }).collect()
    }
}

fn from_pypi(file: &str) -> Option<Query> {
    let sdist = file.strip_suffix(".tar.gz").or_else(|| file.strip_suffix(".zip"));
    let (name, version) = match sdist {
        Some(stem) => stem.rsplit_once('-')?,
        None => wheel(file.strip_suffix(".whl")?)?,
    };
    let url = format!("https://pypi.org/pypi/{name}/{version}/json");
    Some(Query { url, kind: Kind::Pypi(file.to_owned()) })
}

fn wheel(stem: &str) -> Option<(&str, &str)> {
    let mut parts = stem.split('-');
    Some((parts.next()?, parts.next()?))
}

fn from_npm(path: &[&str]) -> Option<Query> {
    let [package @ .., "-", file] = path else { return None };
    let base = package.last()?;
    let version = file.strip_prefix(base)?.strip_prefix('-')?.strip_suffix(".tgz")?;
    let url = format!("https://registry.npmjs.org/{}/{version}", package.join("/"));
    Some(Query { url, kind: Kind::Npm })
}

fn from_crates(path: &[&str]) -> Option<Query> {
    let (name, version) = match path {
        ["crates", name, file] => (name, file.strip_prefix(name)?.strip_prefix('-')?),
        ["api", "v1", "crates", name, version, "download"] => (name, *version),
        _ => return None,
    };
    let version = version.strip_suffix(".crate").unwrap_or(version);
    let url = format!("https://crates.io/api/v1/crates/{name}/{version}");
    Some(Query { url, kind: Kind::Crates })
}

fn from_github(path: &[&str]) -> Option<Query> {
    let [owner, repo, "releases", "download", tag, asset] = path else { return None };
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/tags/{tag}");
    Some(Query { url, kind: Kind::Github((*asset).to_owned()) })
}
