#![doc = include_str!("../docs/targets/behaviour.md")]

use cucumber::{World, given, then, when};
use hash_gordon_core::{
    Algorithm, Claim, Fault, Fingerprint, Found, Hasher, History, Name, Origin, Signed, Source,
    Verdict, Why, listed,
};

#[derive(Debug, Default, World)]
struct Judging {
    bytes: Vec<u8>,
    list: Option<String>,
    history: History,
    verdict: Option<Verdict>,
}

fn print(bytes: &[u8]) -> Fingerprint {
    let mut hasher = Hasher::default();
    hasher.update(bytes);
    hasher.finish()
}

fn remember(world: &mut Judging, bytes: &[u8]) {
    if let Some(name) = Name::new("download") {
        world.history.remember(name, &print(bytes));
    }
}

fn line_for(bytes: &[u8]) -> String {
    format!("{}  download\n", print(bytes).hex(Algorithm::Sha256))
}

#[given(expr = "a download holding {string}")]
fn a_download_holding(world: &mut Judging, text: String) {
    world.bytes = text.into_bytes();
}

#[given("a checksum list naming the same bytes")]
fn a_list_of_the_same(world: &mut Judging) {
    world.list = Some(line_for(&world.bytes));
}

#[given(expr = "a checksum list naming the bytes {string}")]
fn a_list_of(world: &mut Judging, text: String) {
    world.list = Some(line_for(&text.into_bytes()));
}

#[given("it was seen before with the same bytes")]
fn seen_with_the_same(world: &mut Judging) {
    let bytes = world.bytes.clone();
    remember(world, &bytes);
}

#[given(expr = "it was seen before holding {string}")]
fn seen_holding(world: &mut Judging, text: String) {
    remember(world, &text.into_bytes());
}

#[given("that change is accepted")]
fn change_accepted(world: &mut Judging) {
    if let Some(name) = Name::new("download") {
        world.history.forget(&name);
    }
}

#[when("it is judged")]
fn it_is_judged(world: &mut Judging) {
    let published = world.list.as_deref().and_then(|list| listed(list, "download").ok());
    let file = print(&world.bytes);
    let source = |values| {
        let found = Found::Values(values);
        Source { label: "list".to_owned(), origin: Origin::Given, signed: false, found }
    };
    let sources = published.map(source).into_iter().collect();
    let claim = |name| Claim { name, sources, accept_change: false, signed: Signed::Nothing };
    world.verdict = Name::new("download").map(|name| world.history.judge(&claim(name), &file));
}

#[then("the verdict is a match with what was brought")]
fn matched(world: &mut Judging) {
    assert_eq!(world.verdict.take(), Some(Verdict::Matches(Origin::Given)), "verdict");
}

#[then("the verdict is a checksum mismatch")]
fn mismatch(world: &mut Judging) {
    assert_eq!(world.verdict.take(), Some(Verdict::Failed(Fault::Mismatch)), "verdict");
}

#[then("the verdict is changed since it was last seen")]
fn changed(world: &mut Judging) {
    assert_eq!(world.verdict.take(), Some(Verdict::Failed(Fault::Changed)), "verdict");
}

#[then("the verdict is unverified, seen for the first time")]
fn first_seen(world: &mut Judging) {
    assert_eq!(world.verdict.take(), Some(Verdict::Unverified(Why::FirstSeen)), "verdict");
}

#[then("the verdict is unverified, unchanged since it was last seen")]
fn unchanged(world: &mut Judging) {
    assert_eq!(world.verdict.take(), Some(Verdict::Unverified(Why::Unchanged)), "verdict");
}

fn main() {
    futures::executor::block_on(Judging::cucumber().fail_on_skipped().run_and_exit("features"));
}
