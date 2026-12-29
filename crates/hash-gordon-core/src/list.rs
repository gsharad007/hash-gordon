use crate::{Algorithm, Digest};

#[doc = include_str!("../docs/api/bad_line.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLine(pub usize);

#[doc = include_str!("../docs/api/listed.md")]
pub fn listed(list: &str, name: &str) -> Result<Vec<Digest>, BadLine> {
    let lines = list.trim_start_matches('\u{feff}').lines().map(str::trim).enumerate();
    let written = lines.filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
    let entries =
        written.map(|(index, line)| entry(line).ok_or_else(|| BadLine(index.saturating_add(1))));
    entries.filter_map(|read| about(read, name)).collect()
}

type Entry<'a> = (Option<&'a str>, Digest);

fn about(read: Result<Entry<'_>, BadLine>, name: &str) -> Option<Result<Digest, BadLine>> {
    let named = |file: &str| file.strip_prefix("./").unwrap_or(file) == name;
    match read {
        Ok((file, digest)) => file.is_none_or(named).then_some(Ok(digest)),
        Err(bad) => Some(Err(bad)),
    }
}

fn entry(line: &str) -> Option<Entry<'_>> {
    let tag = line.split_once(" (").and_then(|(tag, rest)| Some((Algorithm::named(tag)?, rest)));
    tag.map_or_else(|| plain(line), |(algorithm, rest)| tagged(algorithm, rest))
}

fn plain(line: &str) -> Option<Entry<'_>> {
    let Some((hex, rest)) = line.split_once(' ') else {
        return Digest::parse(line).map(|digest| (None, digest));
    };
    let file = rest.strip_prefix([' ', '*'])?;
    Some((Some(file), Digest::parse(hex)?))
}

fn tagged(algorithm: Algorithm, rest: &str) -> Option<Entry<'_>> {
    let (file, hex) = rest.rsplit_once(") = ")?;
    Some((Some(file), Digest::of(algorithm, hex)?))
}
