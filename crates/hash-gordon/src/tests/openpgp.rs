use std::fs;
use std::process::Command;

use super::Desk;

struct Publisher<'a>(&'a Desk);

impl Publisher<'_> {
    fn new(desk: &Desk) -> Publisher<'_> {
        let publisher = Publisher(desk);
        let home = desk.path("gnupg");
        fs::create_dir(&home).expect("a home for gpg");
        publisher.gpg(&["--quick-gen-key", "test@example.com", "ed25519", "sign", "never"]);
        publisher.gpg(&["--output", &desk.path("key.gpg"), "--export", "test@example.com"]);
        publisher
    }

    fn gpg(&self, args: &[&str]) {
        let done = Command::new("gpg")
            .args(["--homedir", &self.0.path("gnupg"), "--batch", "--quiet", "--yes"])
            .args(["--pinentry-mode", "loopback", "--passphrase", ""])
            .args(args)
            .status()
            .expect("gpg runs");
        assert!(done.success(), "gpg {args:?}");
    }

    fn sign(&self, how: &str, of: &str) -> String {
        let signature = self.0.path(&format!("{of}{how}"));
        self.gpg(&["--output", &signature, how, &self.0.path(of)]);
        signature
    }
}

impl Drop for Publisher<'_> {
    fn drop(&mut self) {
        let home = self.0.path("gnupg");
        let done = Command::new("gpgconf").args(["--homedir", &home, "--kill", "all"]).status();
        assert!(done.is_ok(), "gpg's agent is stopped");
    }
}

#[test]
fn a_detached_signature_over_the_file_verifies_until_it_changes() {
    let desk = Desk::new();
    let publisher = Publisher::new(&desk);
    let signature = publisher.sign("--detach-sign", "abc");
    let args = ["--signature", &signature, "--key", &desk.path("key.gpg")];
    let good = desk.verify(&args);
    assert!(good.code == 0 && good.text.contains("signed by the key"), "{}", good.text);
    fs::write(desk.path("abc"), "xyz").expect("written");
    let bad = desk.verify(&args);
    assert!(bad.code == 1 && bad.text.contains("signature"), "{}", bad.text);
}

#[test]
fn an_armored_key_and_signature_are_read() {
    let desk = Desk::new();
    let publisher = Publisher::new(&desk);
    let (key, signature) = (desk.path("key.asc"), desk.path("abc.asc"));
    publisher.gpg(&["--armor", "--output", &key, "--export", "test@example.com"]);
    publisher.gpg(&["--armor", "--output", &signature, "--detach-sign", &desk.path("abc")]);
    let report = desk.verify(&["--signature", &signature, "--key", &key]);
    assert_eq!(report.code, 0, "{}", report.text);
}

#[test]
fn a_signed_message_is_never_taken_as_a_signature_of_another_file() {
    let desk = Desk::new();
    let publisher = Publisher::new(&desk);
    fs::write(desk.path("other"), "something the publisher signed").expect("written");
    for how in ["--sign", "--clear-sign"] {
        let message = publisher.sign(how, "other");
        let report = desk.verify(&["--signature", &message, "--key", &desk.path("key.gpg")]);
        assert_eq!(report.code, 1, "{how}: {}", report.text);
    }
}

#[test]
fn a_signature_by_a_key_not_given_is_refused() {
    let desk = Desk::new();
    let publisher = Publisher::new(&desk);
    let signature = publisher.sign("--detach-sign", "abc");
    let other = Desk::new();
    let _stranger = Publisher::new(&other);
    let report = desk.verify(&["--signature", &signature, "--key", &other.path("key.gpg")]);
    assert_eq!(report.code, 1, "{}", report.text);
}
