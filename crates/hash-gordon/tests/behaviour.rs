#![doc = include_str!("../docs/targets/behaviour.md")]

use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

use cucumber::{World, given, then, when};

const DAMAGED: &str = "not a history";

#[derive(Debug, World)]
#[world(init = Self::new)]
struct Desk {
    folder: tempfile::TempDir,
    waiting: Vec<(String, Vec<u8>)>,
    code: Option<i32>,
    said: String,
    output: String,
    log: Option<String>,
    history: Option<String>,
}

impl Desk {
    fn new() -> io::Result<Self> {
        let folder = tempfile::tempdir()?;
        let said = String::new();
        let output = String::new();
        let log = None;
        Ok(Self { folder, waiting: Vec::new(), code: None, said, output, history: None, log })
    }

    fn put(&mut self, name: String, bytes: Vec<u8>) {
        self.waiting.push((name, bytes));
    }

    fn fixture(&mut self, name: &str) -> io::Result<()> {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
        let written = self.waiting.iter().any(|(waiting, _)| waiting == name);
        if !written {
            self.put(name.to_owned(), fs::read(PathBuf::from(fixtures).join(name))?);
        }
        Ok(())
    }

    fn run(&mut self, args: Vec<String>) -> io::Result<()> {
        for (name, bytes) in self.waiting.drain(..) {
            fs::write(self.folder.path().join(name), bytes)?;
        }
        let done = Command::new(env!("CARGO_BIN_EXE_hash-gordon"))
            .current_dir(self.folder.path())
            .arg("verify")
            .args(args)
            .args(["--history", "history.tsv"])
            .output()?;
        self.code = done.status.code();
        let stream = if self.code == Some(3) { done.stderr } else { done.stdout };
        self.said = String::from_utf8_lossy(&stream).into_owned();
        self.output.clone_from(&self.said);
        self.history = fs::read_to_string(self.folder.path().join("history.tsv")).ok();
        self.log = fs::read_to_string(self.folder.path().join("history.tsv.log")).ok();
        Ok(())
    }
}

#[given(expr = "a file {word} holding {string}")]
fn a_file(desk: &mut Desk, name: String, text: String) {
    desk.put(name, text.into_bytes());
}

#[given(expr = "a SHA256SUMS listing {word} as holding {string}")]
fn a_list(desk: &mut Desk, name: String, text: String) {
    let mut hasher = hash_gordon_core::Hasher::default();
    hasher.update(&text.into_bytes());
    let line = [hasher.finish().hex(hash_gordon_core::Algorithm::Sha256), name].join("  ");
    desk.put("SHA256SUMS".to_owned(), line.into_bytes());
}

#[given("a damaged history")]
fn a_damaged_history(desk: &mut Desk) {
    desk.put("history.tsv".to_owned(), DAMAGED.into());
}

#[given(expr = "{word} is verified")]
#[when(expr = "{word} is verified")]
fn verified(desk: &mut Desk, name: String) -> io::Result<()> {
    desk.run(vec![name])
}

#[when(expr = "{word} is verified against {word}")]
fn verified_against(desk: &mut Desk, name: String, list: String) -> io::Result<()> {
    desk.run(vec![name, "--checksums".to_owned(), list])
}

#[when(expr = "{word} is verified with the signature {word} and key {word}")]
fn verified_signed(
    desk: &mut Desk,
    name: String,
    signature: String,
    key: String,
) -> io::Result<()> {
    desk.fixture(&signature)?;
    desk.fixture(&key)?;
    desk.run(vec![name, "--signature".to_owned(), signature, "--key".to_owned(), key])
}

#[when(expr = "{word} is verified against the signed {word}")]
fn verified_signed_list(desk: &mut Desk, name: String, list: String) -> io::Result<()> {
    let signature = [list.as_str(), "minisig"].join(".");
    for fixture in [list.as_str(), &signature, "publisher.pub"] {
        desk.fixture(fixture)?;
    }
    let key = "publisher.pub".to_owned();
    let mut args = vec![name, "--checksums".to_owned(), list];
    args.extend(["--signature".to_owned(), signature, "--key".to_owned(), key]);
    desk.run(args)
}

#[when(expr = "{word} is verified expecting the hash of {string}")]
fn verified_expecting(desk: &mut Desk, name: String, text: String) -> io::Result<()> {
    let mut hasher = hash_gordon_core::Hasher::default();
    hasher.update(&text.into_bytes());
    let value = hasher.finish().hex(hash_gordon_core::Algorithm::Sha256);
    desk.run(vec![name, "--expect".to_owned(), value])
}

#[given(expr = "the publisher's signature is beside {word}")]
fn signature_beside(desk: &mut Desk, name: String) -> io::Result<()> {
    desk.fixture("gordon.minisig")?;
    if let Some((waiting, _)) = desk.waiting.last_mut() {
        *waiting = name + ".minisig";
    }
    Ok(())
}

#[when(expr = "{word} is verified with the key {word}")]
fn verified_with_key(desk: &mut Desk, name: String, key: String) -> io::Result<()> {
    desk.fixture(&key)?;
    desk.run(vec![name, "--key".to_owned(), key])
}

#[when(expr = "{word} is verified accepting the change")]
fn verified_accepting(desk: &mut Desk, name: String) -> io::Result<()> {
    desk.run(vec![name, "--accept-change".to_owned()])
}

#[when(expr = "{word} is verified with {word}")]
fn verified_with(desk: &mut Desk, name: String, option: String) -> io::Result<()> {
    desk.run(vec![name, option])
}

#[when(expr = "{word} is verified online from {word}")]
fn verified_online(desk: &mut Desk, name: String, url: String) -> io::Result<()> {
    desk.run(vec![name, "--online".to_owned(), "--url".to_owned(), url])
}

#[then("the accepted change is logged")]
fn logged(desk: &mut Desk) {
    let log = desk.log.take().unwrap_or_default();
    assert!(log.contains("\taccepted\t") && log.ends_with("\tapp.bin\n"), "{log}");
}

#[then(expr = "{string} is not shown")]
fn not_shown(desk: &mut Desk, secret: String) {
    let output = std::mem::take(&mut desk.output);
    let secret = secret.into_boxed_str();
    assert!(!output.is_empty() && !output.contains(&*secret), "{output}");
}

#[then(expr = "it exits {int} and says {word}")]
fn it_exits(desk: &mut Desk, code: i32, word: String) {
    assert_eq!(desk.code.take(), Some(code), "{}", desk.said);
    let said = std::mem::take(&mut desk.said);
    let first = said.split([' ', ':']).next().map(str::to_owned);
    assert_eq!(first, Some(word), "{said}");
}

#[then("there is no history")]
fn no_history(desk: &mut Desk) {
    assert_eq!(desk.history.take(), None, "nothing remembered");
}

#[then("the damaged history is left as it was")]
fn still_damaged(desk: &mut Desk) {
    assert_eq!(desk.history.take().as_deref(), Some(DAMAGED), "untouched");
}

fn main() {
    futures::executor::block_on(Desk::cucumber().fail_on_skipped().run_and_exit("features"));
}
