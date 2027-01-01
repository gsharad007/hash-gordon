use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use hash_gordon_core::{Algorithm, Answer, Fault, Message, Settings, Then, Verdict};

use crate::Error;
use crate::after::{Said, after};
use crate::status::checking;
use crate::watch::log::noted;
use crate::{Outcome, Outside, Request, files, plan, verify};

const LARGEST_MESSAGE: usize = 64 << 10;

#[doc = include_str!("../docs/api/converse.md")]
pub fn converse(from: &mut dyn Read, to: &mut dyn Write, host: &Outside<'_>) -> io::Result<()> {
    while let Some(bytes) = received(from)? {
        send(to, &answered(&bytes, host).to_json())?;
    }
    Ok(())
}

fn received(input: &mut dyn Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0; 4];
    // WHY: the browser closing the pipe is how the conversation ends
    let heard = input.read_exact(&mut length).is_ok();
    let length = usize::try_from(u32::from_ne_bytes(length)).unwrap_or(usize::MAX);
    let wanted = heard && length <= LARGEST_MESSAGE;
    wanted.then(|| body(input, length)).transpose()
}

fn body(input: &mut dyn Read, length: usize) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; length];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn send(output: &mut dyn Write, text: &str) -> io::Result<()> {
    let length = u32::try_from(text.len()).map_err(io::Error::other)?;
    output.write_all(&length.to_ne_bytes())?;
    output.write_all(text.as_bytes())?;
    output.flush()
}

fn answered(bytes: &[u8], outside: &Outside<'_>) -> Answer {
    match Message::parse(bytes) {
        Some(Message::Status) => plain("", ("READY", "the helper is there"), false),
        Some(Message::Verify { file, url, expect }) => judged(&file, (url, expect), outside),
        None => plain("", ("ERROR", "the message was not understood"), false),
    }
}

fn plain(file: &str, (word, reason): (&str, &str), alarm: bool) -> Answer {
    Answer {
        file: file.to_owned(),
        word: word.to_owned(),
        reason: reason.to_owned(),
        sha256: String::new(),
        sources: Vec::new(),
        alarm,
    }
}

// WHY: what came with the request besides the file: its address and a pasted SHA-256
type With = (Option<String>, Option<String>);

fn judged(file: &str, with: With, outside: &Outside<'_>) -> Answer {
    match checked(file, with, outside) {
        Ok(outcome) => told(file, outcome),
        Err(why) => plain(file, ("ERROR", &why.to_string()), true),
    }
}

fn checked(file: &str, with: With, outside: &Outside<'_>) -> Result<Told, Error> {
    let history = files::history_place(None, outside.env)?;
    let settings = plan::load(&history)?;
    let request = request(file, with, &settings);
    let _under_way = checking(&history);
    let outcome = verify(&request, outside.env, outside.fetch)?;
    unremembered(&history, (request.expect.is_some(), &outcome))?;
    Ok(finished(outside, (file, &outcome), (&history, settings.then)))
}

// WHY: bytes a pasted SHA-256 shows to be wrong must not be what the right ones are held against
fn unremembered(history: &Path, (pasted, outcome): (bool, &Outcome)) -> Result<(), Error> {
    if !pasted || outcome.verdict != Verdict::Failed(Fault::Mismatch) {
        return Ok(());
    }
    files::Store::open(history.to_owned())?.forget(&outcome.name, &outcome.file)
}

fn finished(
    outside: &Outside<'_>,
    (file, outcome): (&str, &Outcome),
    (history, then): (&Path, Then),
) -> Told {
    let sha256 = outcome.file.hex(Algorithm::Sha256);
    let said = after(outside, (Path::new(file), outcome), then);
    noted(history, Path::new(file), (said.word, &sha256));
    Told { said, sha256 }
}

struct Told {
    said: Said,
    sha256: String,
}

fn request(file: &str, (url, expect): With, settings: &Settings) -> Request {
    Request {
        file: PathBuf::from(file),
        url: url.filter(|_| settings.online).map(PathBuf::from),
        expect: expect.map(PathBuf::from),
        online: settings.online,
        ..keyed(settings)
    }
}

fn told(file: &str, Told { said, sha256 }: Told) -> Answer {
    let mut answer = plain(file, (said.word, &said.reason), said.alarm);
    answer.sha256 = sha256;
    answer.sources = said.details;
    answer
}

// WHY: a download without a signature of its own is no error here either
fn keyed(settings: &Settings) -> Request {
    let key = settings.key.as_ref().map(PathBuf::from);
    Request { key, signature_optional: true, ..Request::default() }
}
