use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::{Algorithm, Digest, Found, Origin, listed};

#[doc = include_str!("../docs/api/query.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    #[doc = include_str!("../docs/api/query_url.md")]
    pub url: String,
    #[doc = include_str!("../docs/api/query_kind.md")]
    pub kind: Kind,
}

#[doc = include_str!("../docs/api/kind.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    #[doc = include_str!("../docs/api/kind_circl.md")]
    Circl,
    #[doc = include_str!("../docs/api/kind_deps_dev.md")]
    DepsDev(String),
    #[doc = include_str!("../docs/api/kind_software_heritage.md")]
    SoftwareHeritage,
    #[doc = include_str!("../docs/api/kind_pypi.md")]
    Pypi(String),
    #[doc = include_str!("../docs/api/kind_npm.md")]
    Npm,
    #[doc = include_str!("../docs/api/kind_crates.md")]
    Crates,
    #[doc = include_str!("../docs/api/kind_github.md")]
    Github(String),
    #[doc = include_str!("../docs/api/kind_list.md")]
    List(String),
}

impl Query {
    #[doc = include_str!("../docs/api/query_label.md")]
    #[must_use]
    pub fn label(&self) -> String {
        match &self.kind {
            Kind::List(_) => self.url.clone(),
            kind => kind.label().to_owned(),
        }
    }

    #[doc = include_str!("../docs/api/query_origin.md")]
    #[must_use]
    pub const fn origin(&self) -> Origin {
        match self.kind {
            Kind::Circl | Kind::DepsDev(_) | Kind::SoftwareHeritage => Origin::Independent,
            _ => Origin::Download,
        }
    }

    #[doc = include_str!("../docs/api/query_answer.md")]
    #[must_use]
    pub fn answer(&self, body: Option<&str>) -> Found {
        let Some(body) = body else { return Found::Values(Vec::new()) };
        let read = match &self.kind {
            Kind::List(name) => listed(body, name).ok().map(Found::Values),
            kind => serde_json::from_str(body).ok().and_then(|json| kind.read(&json)),
        };
        read.unwrap_or_else(|| Found::Unavailable("the answer could not be read".to_owned()))
    }
}

impl Kind {
    const fn label(&self) -> &'static str {
        match self {
            Self::Circl => "CIRCL hashlookup",
            Self::DepsDev(_) => "deps.dev",
            Self::SoftwareHeritage => "Software Heritage",
            _ => self.publisher(),
        }
    }

    const fn publisher(&self) -> &'static str {
        match self {
            Self::Pypi(_) => "PyPI",
            Self::Npm => "npm",
            Self::Crates => "crates.io",
            _ => "GitHub release",
        }
    }

    fn read(&self, json: &Value) -> Option<Found> {
        match self {
            Self::Circl => circl(json),
            Self::DepsDev(sha256) => deps_dev(json, sha256),
            Self::SoftwareHeritage => held_under(json, "checksums", "sha256"),
            _ => self.published(json),
        }
    }

    fn published(&self, json: &Value) -> Option<Found> {
        match self {
            Self::Pypi(file) => pypi(json, file),
            Self::Npm => npm(json),
            Self::Crates => held_under(json, "version", "checksum"),
            Self::Github(asset) => github(json, asset),
            _ => None,
        }
    }
}

fn held_under(json: &Value, object: &str, key: &str) -> Option<Found> {
    values([field(json.get(object)?, key, Algorithm::Sha256)])
}

fn values<const N: usize>(read: [Option<Digest>; N]) -> Option<Found> {
    let read: Vec<Digest> = read.into_iter().flatten().collect();
    (!read.is_empty()).then_some(Found::Values(read))
}

fn field(json: &Value, key: &str, algorithm: Algorithm) -> Option<Digest> {
    Digest::of(algorithm, json.get(key)?.as_str()?)
}

fn circl(json: &Value) -> Option<Found> {
    if json.get("KnownMalicious").is_some() {
        return Some(Found::Malicious);
    }
    values(CIRCL.map(|(key, algorithm)| field(json, key, algorithm)))
}

const CIRCL: [(&str, Algorithm); 4] = [
    ("SHA-256", Algorithm::Sha256),
    ("SHA-512", Algorithm::Sha512),
    ("SHA-1", Algorithm::Sha1),
    ("MD5", Algorithm::Md5),
];

// WHY: it is asked by the hash and names the packages that hold it, so any result echoes the hash
fn deps_dev(json: &Value, sha256: &str) -> Option<Found> {
    let held = !json.get("results")?.as_array()?.is_empty();
    let echoed = held.then(|| Digest::of(Algorithm::Sha256, sha256)).flatten();
    Some(Found::Values(echoed.into_iter().collect()))
}

struct Entry<'a> {
    found: Option<&'a Value>,
}

fn entry<'a>(json: &'a Value, list: &str, (key, name): (&str, &str)) -> Option<Entry<'a>> {
    let named = |one: &&Value| one.get(key).and_then(Value::as_str) == Some(name);
    Some(Entry { found: json.get(list)?.as_array()?.iter().find(named) })
}

fn pypi(json: &Value, file: &str) -> Option<Found> {
    let Some(found) = entry(json, "urls", ("filename", file))?.found else {
        return Some(Found::Values(Vec::new()));
    };
    let digests = found.get("digests")?;
    values([field(digests, "sha256", Algorithm::Sha256), field(digests, "md5", Algorithm::Md5)])
}

fn github(json: &Value, asset: &str) -> Option<Found> {
    let found = entry(json, "assets", ("name", asset))?;
    let digest = found.found.and_then(|found| found.get("digest")?.as_str());
    let digest = digest.and_then(|digest| digest.strip_prefix("sha256:"));
    let read = digest.and_then(|hex| Digest::of(Algorithm::Sha256, hex));
    Some(Found::Values(read.into_iter().collect()))
}

fn npm(json: &Value) -> Option<Found> {
    let dist = json.get("dist")?;
    let integrity = dist.get("integrity").and_then(Value::as_str);
    let encoded = integrity.and_then(|integrity| integrity.strip_prefix("sha512-"));
    let raw = encoded.and_then(|encoded| STANDARD.decode(encoded).ok());
    let long = raw.and_then(|raw| Digest::raw(Algorithm::Sha512, raw));
    values([long, field(dist, "shasum", Algorithm::Sha1)])
}
