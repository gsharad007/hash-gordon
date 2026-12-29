use std::io::{Read, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Output, Stdio};

use minisign_verify::{Error as Minisign, PublicKey, Signature, StreamVerifier};
use tempfile::TempDir;

use crate::Error;
use crate::desktop::quiet;
use crate::files;
use crate::waits::{self, QUICK};

type Each<'a> = &'a mut dyn FnMut(&[u8]);

pub(crate) struct Signer {
    signature: Vec<u8>,
    key: Vec<u8>,
}

impl Signer {
    pub(crate) fn read(signature: &Path, key: &Path) -> Result<Self, Error> {
        Ok(Self { signature: files::bytes(signature)?, key: files::bytes(key)? })
    }

    pub(crate) fn fits(&self) -> bool {
        is_minisign(&self.signature) == is_minisign(&self.key)
    }

    pub(crate) fn check(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, Error> {
        if is_minisign(&self.signature) {
            self.minisign(data, each)
        } else {
            self.openpgp(data, each)
        }
    }

    fn minisign(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, Error> {
        let (key, signature) = self.decoded()?;
        match key.verify_stream(&signature) {
            Ok(verifier) => streamed(verifier, data, each),
            Err(Minisign::UnexpectedKeyId) => read(data, each).map(|()| false),
            Err(error) => Err(Error::Signature(error.to_string())),
        }
    }

    fn decoded(&self) -> Result<(PublicKey, Signature), Error> {
        let key = PublicKey::decode(&text(&self.key)?);
        let signature = Signature::decode(&text(&self.signature)?);
        let key = key.map_err(|error| Error::Key(error.to_string()))?;
        Ok((key, signature.map_err(|error| Error::Signature(error.to_string()))?))
    }

    fn openpgp(&self, data: &mut dyn Read, each: Each<'_>) -> Result<bool, Error> {
        let folder = tempfile::tempdir().map_err(Error::TemporaryFolder)?;
        let done = fed(self.gpgv(&folder)?, data, each)?;
        Ok(good(&String::from_utf8_lossy(&done.stdout)))
    }

    fn gpgv(&self, folder: &TempDir) -> Result<Child, Error> {
        let signature = write(folder, "signature", &self.signature)?;
        let keyring = self.keyring(folder)?;
        let mut gpgv = Command::new("gpgv");
        gpgv.arg("--homedir").arg(folder.path()).args(["--status-fd", "1", "--keyring"]);
        gpgv.arg(keyring).arg(signature).arg("-");
        gpgv.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        quiet(&mut gpgv).spawn().map_err(Error::NoGpgv)
    }

    fn keyring(&self, folder: &TempDir) -> Result<std::path::PathBuf, Error> {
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
) -> Result<bool, Error> {
    read(data, &mut |piece| {
        verifier.update(piece);
        each(piece);
    })?;
    Ok(verifier.finalize().is_ok())
}

fn fed(mut child: Child, data: &mut dyn Read, each: Each<'_>) -> Result<Output, Error> {
    let mut input = child.stdin.take();
    read(data, &mut |piece| {
        each(piece);
        feed(&mut input, piece);
    })?;
    drop(input);
    waits::finished(child, QUICK).map_err(Error::Gpgv)
}

fn dearmor(folder: &TempDir, from: &Path, to: &Path) -> Result<(), Error> {
    let mut gpg = Command::new("gpg");
    gpg.arg("--homedir").arg(folder.path()).args(["--batch", "--quiet", "--output"]);
    gpg.arg(to).arg("--dearmor").arg(from).stderr(Stdio::null());
    let done = waits::status(quiet(&mut gpg), QUICK);
    let done = done.map_err(Error::NoGpg)?;
    done.success().then_some(()).ok_or(Error::NotOpenPgp)
}

fn write(folder: &TempDir, name: &str, bytes: &[u8]) -> Result<std::path::PathBuf, Error> {
    let place = folder.path().join(name);
    std::fs::write(&place, bytes).map_err(Error::TemporaryFile)?;
    Ok(place)
}

fn read(data: &mut dyn Read, each: &mut dyn FnMut(&[u8])) -> Result<(), Error> {
    files::pieces(data, each).map_err(Error::SignedData)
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

fn text(bytes: &[u8]) -> Result<String, Error> {
    String::from_utf8(bytes.to_vec()).map_err(|_| Error::MinisignNotText)
}
