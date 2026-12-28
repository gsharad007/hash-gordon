use hash_gordon_core::{Algorithm, described, source_line};

use crate::{Outcome, Report};

pub(crate) fn report(seen: &Outcome) -> Report {
    let (word, reason) = described(seen.verdict);
    let mut text = format!("{word} {}: {reason}\n", seen.name);
    text.push_str(warning(seen));
    text.extend(Algorithm::ALL.into_iter().map(|one| hash(one, seen)));
    text.extend(seen.sources.iter().map(|source| source_line(source, &seen.file)));
    text.extend(notes(seen));
    Report { code: seen.code(), text }
}

fn warning(seen: &Outcome) -> &'static str {
    let harmful =
        "MALWARE INDICATOR: a source knows this file as malicious, whatever its bytes are\n";
    if seen.flagged() { harmful } else { "" }
}

fn hash(one: Algorithm, seen: &Outcome) -> String {
    format!("{:<9}{}\n", one.label(), seen.file.hex(one))
}

fn notes(seen: &Outcome) -> impl Iterator<Item = String> {
    let unasked = seen.left.online.then_some("online sources: not asked (--online)\n");
    let unchecked =
        seen.left.signature.then_some("a signature is beside the file: give --key to check it\n");
    let fixed = unasked.into_iter().chain(unchecked).map(str::to_owned);
    accepted(seen).into_iter().chain(fixed)
}

fn accepted(seen: &Outcome) -> Option<String> {
    let replaced = seen.replaced.as_ref().filter(|_| !seen.verdict.is_failure());
    replaced.map(|old| format!("history: replaced {old}, accepted and logged\n"))
}
