use hash_gordon_core::{Algorithm, Fault, Origin, Proof, Source, Standing, Verdict, Why};

use crate::{Outcome, Report};

pub(crate) fn report(seen: &Outcome) -> Report {
    let (word, reason) = described(seen.verdict);
    let mut text = format!("{word} {}: {reason}\n", seen.name);
    text.push_str(warning(seen));
    text.extend(Algorithm::ALL.into_iter().map(|one| hash(one, seen)));
    text.extend(seen.sources.iter().map(|source| line(source, seen)));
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

pub(crate) fn line(source: &Source, seen: &Outcome) -> String {
    let signed = if source.signed { " (signed)" } else { "" };
    printable(&format!("source {}{signed}: {}", source.label, words(source.standing(&seen.file))))
}

fn words(standing: Standing<'_>) -> String {
    match standing {
        Standing::Agrees(one) => format!("agrees by {}", one.label()),
        Standing::Differs => "DIFFERS".to_owned(),
        Standing::Silent => "has nothing on it".to_owned(),
        Standing::Unavailable(why) => format!("unavailable: {why}"),
        Standing::Malicious => "KNOWS IT AS MALICIOUS".to_owned(),
    }
}

fn printable(line: &str) -> String {
    let shown = line.chars().map(|one| if one.is_control() { ' ' } else { one });
    shown.chain(['\n']).collect()
}

const AGREED: &str = "what you brought and the download agree, unsigned";

pub(crate) const fn described(verdict: Verdict) -> (&'static str, &'static str) {
    match verdict {
        Verdict::Verified(proof) => ("VERIFIED", verified(proof)),
        Verdict::Corroborated => ("CORROBORATED", AGREED),
        Verdict::Matches(origin) => ("MATCHES", matched(origin)),
        Verdict::Failed(fault) => ("FAILED", failed(fault)),
        Verdict::Unverified(why) => ("UNVERIFIED", unverified(why)),
    }
}

const fn matched(origin: Origin) -> &'static str {
    match origin {
        Origin::Given => "matches the value you brought, which is not signed",
        Origin::Download => "matches only what came with the download",
        Origin::Independent => "a file this service knows, which is not proof",
    }
}

const fn verified(proof: Proof) -> &'static str {
    match proof {
        Proof::SignedFile => "signed by the key you gave",
        Proof::SignedList => "matches a checksum list signed by the key you gave",
    }
}

const fn failed(fault: Fault) -> &'static str {
    match fault {
        Fault::Mismatch => "a source gives a different hash",
        Fault::BadSignature => "a signature is not a good one from the key you gave",
        Fault::Changed => "changed since it was last seen (--accept-change if you expected that)",
    }
}

const fn unverified(why: Why) -> &'static str {
    match why {
        Why::FirstSeen => "nothing to compare with; seen for the first time and now remembered",
        Why::Unchanged => "nothing to compare with; unchanged since it was last seen",
        Why::NotListed => "the checksum lists do not name it",
        Why::ChangeAccepted => "nothing to compare with; the change was accepted",
        Why::WeakOnly => "only MD5 or SHA-1 agrees, and both can be forged",
    }
}
