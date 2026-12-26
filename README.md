# Hash Gordon - Defender of Binary Integrity

Never trust. Independently verify.

## Use

```bash
cargo build --release
target/release/hash-gordon verify app.iso --online --url https://example.org/app.iso
target/release/hash-gordon verify app.iso --expect <hash-from-somewhere-else>
target/release/hash-gordon verify app.iso --key publisher.asc
```

Each run computes SHA-256, SHA-512, SHA-384, SHA3-256, SHA3-512, BLAKE2b, BLAKE3, SHA-1 and MD5,
then compares them with every source it has:

- checksum lists beside the file, such as `SHA256SUMS` or `app.iso.sha512`;
- `--checksums` and `--expect`;
- with `--key`, the Minisign or detached OpenPGP signatures beside the file and the lists;
- with `--online`, the CIRCL hashlookup database of known files;
- with `--online` and `--url`, the download's own server: the PyPI, npm, crates.io or GitHub release
  record, or the checksum lists beside the address.

Any source that gives a different hash fails the file. Only a signature verifies it:

| Answer | Meaning | Exit |
| --- | --- | --- |
| `VERIFIED` | Signed by the key you gave | 0 |
| `CORROBORATED` | What you brought and the download agree, unsigned | 2 |
| `MATCHES` | One unsigned source agrees, or CIRCL knows the file | 2 |
| `UNVERIFIED` | Nothing confirms it | 2 |
| `FAILED` | A hash, a signature or the history disagrees | 1 |

A file that CIRCL knows as malicious gets a separate `MALWARE INDICATOR` line and exit 1, whatever
the answer. An error exits 3. MD5 and SHA-1 can fail a file but never confirm one.

Nothing is sent anywhere without `--online`. With it, CIRCL gets the file's SHA-256 and, with
`--url`, the download's server is asked about the file. Servers are reached with `curl` over HTTPS,
at public internet addresses only, and OpenPGP needs GnuPG. An address with a user name or password
is refused. Behind a proxy it is the proxy that resolves names, so the address rule is only as good
as the proxy's.

What it does not do:

- No source covers every file. Silence from one says nothing either way.
- Agreement is not proof of who published a file. Only a signature is, and only as far as you trust
  where you got the key: a key from the server that served the file proves nothing.
- A signature proves who signed, not that this is the release you asked for.
- Sigstore and Windows Authenticode signatures are not read, and no key is remembered for you.
- `gpgv` is run without a time limit. OpenPGP checks are not tested on Windows.

Every file name is remembered with its SHA-256, so the same name with new bytes fails until you pass
`--accept-change`, which is logged beside the history. `--help` lists the options.

## Watch downloads

`hash-gordon-watch` is a background program, not a service: it runs as you, and only when you start
it or turn it on for your logins.

```bash
target/release/hash-gordon autostart on --folder ~/Downloads --online
target/release/hash-gordon autostart off
target/release/hash-gordon watch --folder ~/Downloads --once
```

`autostart on` writes a startup entry (`~/.config/autostart` on Linux, the `Run` registry key on
Windows) that takes effect at your next login. Keep the two programs together and where they are.

The watcher looks every 5 seconds and checks a file once it has not changed for 30 seconds, leaving
hidden and partly downloaded files alone. Each result is one line of `watch.tsv` beside the history:
time, answer, SHA-256, size, modification time and path. A failed check, a malware indication or a
file it could not check raises a desktop notification (`notify-send` on Linux). Only one watcher runs
per history.

What it does not do:

- It sees only the folders you give it, `Downloads` by default, not their subfolders, and not
  downloads saved elsewhere.
- It does not hold a file back: you can open a download before it has been checked.
- A change that keeps both size and modification time goes unnoticed.
- It does not know where a file came from, so `--online` asks only CIRCL.
- There is no macOS startup entry, and the Windows startup entry and notification are not tested.

## License

[Hash Gordon No-AI License 1.0](LICENSE): MIT terms plus a ban on AI training and AI access.
The source is available, but this is not an open source license as the OSI defines it.

By contributing, you license your contribution under the same terms and give the copyright holder
written permission to waive condition 2 for it.
