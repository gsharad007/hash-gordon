use hash_gordon_core::{Algorithm, Fault, Origin, Proof, Source, Standing, Verdict, Why};

use crate::Report;
use crate::gather::Gathered;

pub(crate) fn report(seen: &Gathered, verdict: Verdict) -> Report {
    let (code, word, reason) = described(verdict);
    let mut text = format!("{word} {}: {reason}\n", seen.claim.name.text());
    text.extend(Algorithm::ALL.into_iter().map(|one| hash(one, seen)));
    text.extend(seen.claim.sources.iter().map(|source| line(source, seen)));
    text.push_str(hint(seen));
    Report { code, text }
}

fn hash(one: Algorithm, seen: &Gathered) -> String {
    format!("{:<9}{}\n", one.label(), seen.file.hex(one))
}

const fn hint(seen: &Gathered) -> &'static str {
    if seen.unchecked { "a signature is beside the file: give --key to check it\n" } else { "" }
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

const fn described(verdict: Verdict) -> (u8, &'static str, &'static str) {
    match verdict {
        Verdict::Verified(proof) => (0, "VERIFIED", verified(proof)),
        Verdict::Corroborated => (0, "CORROBORATED", "independent sources agree, none signed"),
        Verdict::Matches(origin) => matched(origin),
        Verdict::Failed(fault) => (1, "FAILED", failed(fault)),
        Verdict::Unverified(why) => (2, "UNVERIFIED", unverified(why)),
    }
}

const fn matched(origin: Origin) -> (u8, &'static str, &'static str) {
    match origin {
        Origin::Given => {
            (0, "MATCHES", "matches the value you brought, and nothing else confirms it")
        }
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
        Fault::KnownMalicious => "a source knows this file as malicious",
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
