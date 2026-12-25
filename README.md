# Hash Gordon - Defender of Binary Integrity

Never trust. Independently verify.

## Use

```bash
cargo build --release
target/release/hash-gordon verify app.iso --checksums SHA256SUMS
target/release/hash-gordon verify app.iso --expect <sha256-or-sha512>
target/release/hash-gordon verify app.iso --signature app.iso.sig --key publisher.asc
target/release/hash-gordon verify app.iso --checksums SHA256SUMS \
  --signature SHA256SUMS.minisig --key publisher.pub
```

A signature covers the checksum list when `--checksums` is given, and the file otherwise. Minisign
signatures and detached OpenPGP signatures are read; OpenPGP needs GnuPG installed. Get the public
key from somewhere other than the download: a key from the same server proves nothing.

The exit status is 0 for verified, 1 for failed, 2 for unverified and 3 for an error. Every file name
is remembered with its SHA-256, so the same name with new bytes fails until you pass
`--accept-change`. `--help` lists the options.

What it does not do yet:

- Without a signature, a match proves the file equals what the list says, not who published it.
- A signature proves who signed, not that this is the release you asked for: an older signed release,
  or another signed product listed by hash alone, still verifies.
- Sigstore and Windows Authenticode signatures are not read, and no key is remembered for you.
- `gpgv` is run without a time limit. OpenPGP checks are not tested on Windows.
- It reads the file once. It cannot stop the file being changed or run afterwards.
- Versioned names such as `app-1.2.iso` are separate names, so the history only catches a
  replacement under the same name.

## License

[Hash Gordon No-AI License 1.0](LICENSE): MIT terms plus a ban on AI training and AI access.
The source is available, but this is not an open source license as the OSI defines it.

By contributing, you license your contribution under the same terms and give the copyright holder
written permission to waive condition 2 for it.
