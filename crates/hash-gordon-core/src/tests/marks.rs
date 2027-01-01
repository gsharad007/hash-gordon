use std::collections::BTreeSet;

use crate::{
    Hasher, Mark, Note, Origin, Proof, Verdict, Why, dated, describes, ico, is_record,
    may_describe, mime_package, shown_address, svg, zone_address,
};

#[test]
fn each_verdict_has_a_mark_and_a_record_name_of_its_own() {
    let verdicts = [
        (Verdict::Verified(Proof::SignedFile), Mark::Verified),
        (Verdict::Corroborated, Mark::Matched),
        (Verdict::Matches(Origin::Given), Mark::Matched),
        (Verdict::Unverified(Why::FirstSeen), Mark::Unverified),
    ];
    for (verdict, mark) in verdicts {
        assert_eq!(Mark::of(verdict), mark);
    }
    let names = Mark::ALL.map(|mark| mark.record("a.iso"));
    assert_eq!(names[0], "a.iso.hg-verified");
    assert!(names.iter().all(|name| is_record(name)), "{names:?}");
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), 4);
    for other in ["a.iso", "a.hg-other", "a.hg-", "hg-verified"] {
        assert!(!is_record(other), "{other}");
    }
    let emblems = Mark::ALL.map(Mark::emblem);
    let (good, bad) = (Some("emblem-default"), Some("emblem-important"));
    assert_eq!(emblems, [good, good, None, bad]);
}

fn noted(details: &[String]) -> String {
    let mut hasher = Hasher::default();
    hasher.update(b"abc");
    let file = hasher.finish();
    let (name, word, reason) = ("a\nb", "FAILED", "a source gives a different hash");
    Note { name, word, reason, at: 0, details, file: &file }.text()
}

#[test]
fn a_record_is_comments_and_hashes_that_read_back() {
    let text = noted(&["source x: DIFFERS\n".to_owned()]);
    assert!(text.starts_with("# Hash Gordon record of a b\n# status: FAILED - "), "{text}");
    assert!(text.contains("# checked: 1970-01-01 00:00:00 UTC\n# source x: DIFFERS\n"));
    assert!(text.contains("\nSHA256 = ba7816bf") && text.contains("\nBLAKE2b = "));
    assert_eq!(text.matches("a b").count(), 1, "named once, at the top: {text}");
}

#[test]
fn times_are_written_as_dates() {
    let known = [
        (951_782_400, "2000-02-29 00:00:00 UTC"),
        (1_798_329_599, "2026-12-26 23:59:59 UTC"),
        (4_107_542_400, "2100-03-01 00:00:00 UTC"),
        (1_704_067_200, "2024-01-01 00:00:00 UTC"),
    ];
    for (seconds, date) in known {
        assert_eq!(dated(seconds), date);
    }
}

#[test]
fn lists_and_signatures_are_known_by_what_they_speak_for() {
    let names = ["a.iso", "a.iso.sha256", "b.zip", "b.zip.asc", "SUMS.sha", "c"];
    let names: BTreeSet<String> = names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(describes("a.iso.sha256", &names), BTreeSet::from(["a.iso"]));
    assert_eq!(describes("b.zip.asc", &names), BTreeSet::from(["b.zip"]));
    assert_eq!(describes("a.iso", &names), BTreeSet::new());
    let mut names = names;
    names.extend(["SHA256SUMS", "SHA256SUMS.asc"].map(str::to_owned));
    let signed = describes("SHA256SUMS.asc", &names);
    assert!(signed.contains("SHA256SUMS") && signed.contains("c"), "through the list: {signed:?}");
    assert!(!signed.contains("SHA256SUMS.asc"), "{signed:?}");
}

#[test]
// WHY: drawing is millions of steps to an interpreter, and holds nothing unsafe
#[cfg_attr(miri, ignore)]
fn every_mark_has_its_own_icon() {
    let icons: BTreeSet<Vec<u8>> = Mark::ALL.map(ico).into_iter().collect();
    assert_eq!(icons.len(), 4);
    for icon in &icons {
        assert_eq!(icon.len(), 22 + 40 + 32 * 32 * 4 + 128);
        assert_eq!(icon.get(14..18), Some(&4264_u32.to_le_bytes()[..]), "stated size");
    }
    let drawn: BTreeSet<String> = Mark::ALL.map(svg).into_iter().collect();
    assert!(drawn.len() == 4 && drawn.iter().all(|one| one.starts_with("<svg ")), "{drawn:?}");
    let package = mime_package();
    for mark in Mark::ALL {
        let key = mark.key();
        assert!(package.contains(&format!("<glob pattern=\"*.hg-{key}\"/>")), "{package}");
    }
}

#[test]
fn a_download_mark_gives_its_web_address_without_secrets() {
    let zone = "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://example.org/a\r\n";
    assert_eq!(zone_address(zone), Some("https://example.org/a"));
    for none in ["", "HostUrl=about:internet", "ReferrerUrl=https://x.org/"] {
        assert_eq!(zone_address(none), None, "{none}");
    }
    let secret = "https://me:pw@example.org/a/b?token=1#part";
    assert_eq!(shown_address(secret), "https://example.org/a/b");
    assert_eq!(shown_address("http://x.org"), "http://x.org");
    assert_eq!(shown_address("odd?x"), "odd");
}

#[test]
fn only_names_that_could_be_lists_or_signatures_are_looked_into() {
    for name in ["a.sha256", "SHA256SUMS", "checksums.txt", "a.md5sum", "a.asc", "a.zip.minisig"] {
        assert!(may_describe(name), "{name}");
    }
    for name in ["a.iso", "notes.txt", "setup.exe", "sha256"] {
        assert!(!may_describe(name), "{name}");
    }
}
