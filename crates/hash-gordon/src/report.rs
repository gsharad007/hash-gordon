use hash_gordon_core::{Algorithm, Fault, Origin, Proof, Source, Standing, Verdict, Why, flagged};

use crate::Report;
use crate::files::Settled;
use crate::gather::Gathered;

pub(crate) fn report(seen: &Gathered, settled: &Settled) -> Report {
    let (code, word, reason) = described(settled.verdict);
    let mut text = format!("{word} {}: {reason}\n", seen.claim.name.text());
    let code = if flagged(&seen.claim.sources) { 1 } else { code };
    text.push_str(warning(seen));
    text.extend(Algorithm::ALL.into_iter().map(|one| hash(one, seen)));
    text.extend(seen.claim.sources.iter().map(|source| line(source, seen)));
    text.extend(notes(seen, settled));
    Report { code, text }
}

fn warning(seen: &Gathered) -> &'static str {
    let harmful =
        "MALWARE INDICATOR: a source knows this file as malicious, whatever its bytes are\n";
    if flagged(&seen.claim.sources) { harmful } else { "" }
}

fn hash(one: Algorithm, seen: &Gathered) -> String {
    format!("{:<9}{}\n", one.label(), seen.file.hex(one))
}

fn notes(seen: &Gathered, settled: &Settled) -> impl Iterator<Item = String> {
    let unasked = seen.unasked.then_some("online sources: not asked (--online)\n");
    let unchecked =
        seen.unchecked.then_some("a signature is beside the file: give --key to check it\n");
    let fixed = unasked.into_iter().chain(unchecked).map(str::to_owned);
    accepted(settled).into_iter().chain(fixed)
}

fn accepted(settled: &Settled) -> Option<String> {
    let replaced = settled.replaced.as_ref().filter(|_| !settled.verdict.is_failure());
    replaced.map(|old| format!("history: replaced {old}, accepted and logged\n"))
}

fn line(source: &Source, seen: &Gathered) -> String {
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

const fn described(verdict: Verdict) -> (u8, &'static str, &'static str) {
    match verdict {
        Verdict::Verified(proof) => (0, "VERIFIED", verified(proof)),
        Verdict::Corroborated => (2, "CORROBORATED", AGREED),
        Verdict::Matches(origin) => matched(origin),
        Verdict::Failed(fault) => (1, "FAILED", failed(fault)),
        Verdict::Unverified(why) => (2, "UNVERIFIED", unverified(why)),
    }
}

const fn matched(origin: Origin) -> (u8, &'static str, &'static str) {
    match origin {
        Origin::Given => (2, "MATCHES", "matches the value you brought, which is not signed"),
        Origin::Download => (2, "MATCHES", "matches only what came with the download"),
        Origin::Independent => (2, "MATCHES", "a file this service knows, which is not proof"),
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
