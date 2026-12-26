# Hash Gordon - Defender of Binary Integrity

Never trust. Independently verify.

## Use

```bash
cargo build --release
target/release/hash-gordon verify app.iso --url https://example.org/app.iso
target/release/hash-gordon verify app.iso --expect <hash-from-somewhere-else>
target/release/hash-gordon verify app.iso --key publisher.asc
```

Each run computes SHA-256, SHA-512, SHA-384, SHA3-256, SHA3-512, BLAKE2b, BLAKE3, SHA-1 and MD5,
then compares them with every source it can reach:

- checksum lists beside the file, such as `SHA256SUMS` or `app.iso.sha512`;
- `--checksums` and `--expect`;
- the CIRCL hashlookup database of known files;
- with `--url`, the download's own server: the PyPI, npm, crates.io or GitHub release record, or the
  checksum lists beside the address;
- with `--key`, the Minisign or detached OpenPGP signatures beside the file and the lists.

Any source that gives a different hash fails the file. Otherwise the answer says how much agrees:

| Answer | Meaning | Exit |
| --- | --- | --- |
| `VERIFIED` | Signed by the key you gave | 0 |
| `CORROBORATED` | Sources of two origins agree | 0 |
| `MATCHES` | Only one origin agrees | 0 if you brought the value, else 2 |
| `UNVERIFIED` | Nothing confirms it | 2 |
| `FAILED` | A hash, a signature or the history disagrees | 1 |

An error exits 3. An origin is what you brought, the server the file came from, or a service that
does not serve it. MD5 and SHA-1 can fail a file but never confirm one.

`--offline` asks no server. Without it, CIRCL is sent the file's SHA-256, and the download's server
is asked about the file. Servers are reached with `curl`, and OpenPGP needs GnuPG.

What it does not do:

- No source covers every file. Silence from one says nothing either way.
- Agreement is not proof of who published a file. Only a signature is, and only as far as you trust
  where you got the key: a key from the server that served the file proves nothing.
- A signature proves who signed, not that this is the release you asked for.
- Sigstore and Windows Authenticode signatures are not read, and no key is remembered for you.
- `gpgv` is run without a time limit. OpenPGP checks are not tested on Windows.

Every file name is remembered with its SHA-256, so the same name with new bytes fails until you pass
`--accept-change`. `--help` lists the options.

## License

[Hash Gordon No-AI License 1.0](LICENSE): MIT terms plus a ban on AI training and AI access.
The source is available, but this is not an open source license as the OSI defines it.

By contributing, you license your contribution under the same terms and give the copyright holder
written permission to waive condition 2 for it.
