use std::io::{Read, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Output, Stdio};

use minisign_verify::{Error, PublicKey, Signature, StreamVerifier};
use tempfile::TempDir;

use crate::desktop::quiet;
use crate::files;
use crate::waits::{self, QUICK};

type Each<'a> = &'a mut dyn FnMut(&[u8]);

pub(crate) struct Signer {
    signature: Vec<u8>,
    key: Vec<u8>,
}

impl Signer {
    pub(crate) fn read(signature: &Path, key: &Path) -> Result<Self, String> {
        Ok(Self { signature: files::bytes(signature)?, key: files::bytes(key)? })
    }

    pub(crate) fn fits(&self) -> bool {
        is_minisign(&self.signature) == is_minisign(&self.key)
    }

    pub(crate) fn check(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, String> {
        if is_minisign(&self.signature) {
            self.minisign(data, each)
        } else {
            self.openpgp(data, each)
        }
    }

    fn minisign(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, String> {
        let (key, signature) = self.decoded()?;
        match key.verify_stream(&signature) {
            Ok(verifier) => streamed(verifier, data, each),
            Err(Error::UnexpectedKeyId) => read(data, each).map(|()| false),
            Err(error) => Err(told("the signature", &error)),
        }
    }

    fn decoded(&self) -> Result<(PublicKey, Signature), String> {
        let key = PublicKey::decode(&text(&self.key)?);
        let signature = Signature::decode(&text(&self.signature)?);
        let key = key.map_err(|error| told("the key", &error))?;
        Ok((key, signature.map_err(|error| told("the signature", &error))?))
    }

    fn openpgp(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, String> {
        let folder = tempfile::tempdir().map_err(|error| told("a temporary folder", &error))?;
        let done = fed(self.gpgv(&folder)?, data, each)?;
        Ok(good(&String::from_utf8_lossy(&done.stdout)))
    }

    fn gpgv(&self, folder: &TempDir) -> Result<Child, String> {
        let signature = write(folder, "signature", &self.signature)?;
        let keyring = self.keyring(folder)?;
        let mut gpgv = Command::new("gpgv");
        gpgv.arg("--homedir").arg(folder.path()).args(["--status-fd", "1", "--keyring"]);
        gpgv.arg(keyring).arg(signature).arg("-");
        gpgv.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        quiet(&mut gpgv).spawn().map_err(|error| told("gpgv (install GnuPG)", &error))
    }

    fn keyring(&self, folder: &TempDir) -> Result<std::path::PathBuf, String> {
        if !self.key.starts_with(b"-----BEGIN PGP") {
            return write(folder, "keyring", &self.key);
        }
        let armored = write(folder, "armored", &self.key)?;
        let keyring = folder.path().join("keyring");
        dearmor(folder, &armored, &keyring)?;
        Ok(keyring)
    }
}

fn is_minisign(bytes: &[u8]) -> bool {
    bytes.starts_with(b"untrusted comment:")
}

fn streamed(
    mut verifier: StreamVerifier<'_>,
    data: &mut dyn Read,
    each: Each<'_>,
) -> Result<bool, String> {
    read(data, &mut |piece| {
        verifier.update(piece);
        each(piece);
    })?;
    Ok(verifier.finalize().is_ok())
}

fn fed(mut child: Child, data: &mut dyn Read, each: Each<'_>) -> Result<Output, String> {
    let mut input = child.stdin.take();
    read(data, &mut |piece| {
        each(piece);
        feed(&mut input, piece);
    })?;
    drop(input);
    waits::finished(child, QUICK).map_err(|error| told("gpgv", &error))
}

fn dearmor(folder: &TempDir, from: &Path, to: &Path) -> Result<(), String> {
    let mut gpg = Command::new("gpg");
    gpg.arg("--homedir").arg(folder.path()).args(["--batch", "--quiet", "--output"]);
    gpg.arg(to).arg("--dearmor").arg(from).stderr(Stdio::null());
    let done = waits::status(quiet(&mut gpg), QUICK);
    let done = done.map_err(|error| told("gpg (install GnuPG)", &error))?;
    done.success().then_some(()).ok_or_else(|| "the key is not a readable OpenPGP key".to_owned())
}

fn write(folder: &TempDir, name: &str, bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    let place = folder.path().join(name);
    std::fs::write(&place, bytes).map_err(|error| told("a temporary file", &error))?;
    Ok(place)
}

fn read(data: &mut dyn Read, each: &mut dyn FnMut(&[u8])) -> Result<(), String> {
    files::pieces(data, each).map_err(|error| told("the signed data", &error))
}

// WHY: gpgv may stop reading early; its status lines then carry no good signature
fn feed(input: &mut Option<ChildStdin>, piece: &[u8]) {
    if input.as_mut().is_some_and(|input| input.write_all(piece).is_err()) {
        *input = None;
    }
}

pub(crate) fn good(status: &str) -> bool {
    let word = |line: &str| line.strip_prefix("[GNUPG:] ")?.split(' ').next().map(str::to_owned);
    let words: Vec<String> = status.lines().filter_map(word).collect();
    let has = |wanted: &str| words.iter().any(|word| word == wanted);
    let spoiled = ["BADSIG", "EXPSIG", "EXPKEYSIG", "REVKEYSIG"].iter().any(|word| has(word));
    has("GOODSIG") && has("VALIDSIG") && !spoiled
}

fn text(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec()).map_err(|_| "a Minisign file is not text".to_owned())
}

fn told(what: &str, error: &dyn std::fmt::Display) -> String {
    format!("{what}: {error}")
}
