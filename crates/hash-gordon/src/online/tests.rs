use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use hash_gordon_core::{Found, Hasher};

use super::ask;
use crate::Error;

fn waited_for(started: &AtomicUsize, others: usize) -> bool {
    started.fetch_add(1, Ordering::SeqCst);
    (0..400).any(|_| {
        thread::sleep(Duration::from_millis(5));
        started.load(Ordering::SeqCst) == others
    })
}

#[test]
fn every_source_is_asked_at_once() {
    let started = AtomicUsize::new(0);
    let url = Path::new("https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz");
    let together = |_: &str| waited_for(&started, 4).then_some(None).ok_or(Error::CurlSilent);
    let said = ask(Some(url), &Hasher::default().finish(), &together);
    let labels: Vec<&str> = said.iter().map(|source| source.label.as_str()).collect();
    assert_eq!(labels, ["CIRCL hashlookup", "deps.dev", "Software Heritage", "npm"]);
    assert!(said.iter().all(|source| source.found == Found::Values(Vec::new())), "{said:?}");
}
