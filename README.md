# Hash Gordon - Defender of Binary Integrity

Never trust. Independently verify.

![Hash Gordon icon: a royal purple shield with a white hash](extension/icon.svg)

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
- with `--online`, the CIRCL hashlookup database of known files, deps.dev's index of package files
  and the Software Heritage archive;
- with `--online` and `--url`, the download's own server: the PyPI, npm, crates.io or GitHub release
  record, or the checksum lists beside the address.

Any source that gives a different hash fails the file. Only a signature verifies it:

| Answer | Meaning | Exit |
| --- | --- | --- |
| `VERIFIED` | Signed by the key you gave | 0 |
| `CORROBORATED` | What you brought and the download agree, unsigned | 2 |
| `MATCHES` | One unsigned source agrees, or a database or archive knows the file | 2 |
| `UNVERIFIED` | Nothing confirms it | 2 |
| `FAILED` | A hash, a signature or the history disagrees | 1 |

A file that CIRCL knows as malicious gets a separate `MALWARE INDICATOR` line and exit 1, whatever
the answer. An error exits 3. MD5 and SHA-1 can fail a file but never confirm one.

The app and the extension ask online unless you turn that off; `verify` asks only with `--online`.
When asking, CIRCL, deps.dev and Software Heritage get the
file's SHA-256 and, with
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
- OpenPGP checks are not tested on Windows.

Nothing is waited for or read without limit: a program it runs is stopped after 30 seconds (an
antivirus scan after ten minutes), a list or signature over 16 MiB is refused and so is a history
over 64 MiB.

Every file name is remembered with its SHA-256, so the same name with new bytes fails until you pass
`--accept-change`, which is logged beside the history. The background app remembers a file inside a
subfolder by its whole place instead, so that two files of one name in different folders are not
taken for one. `--help` lists the options.

## The background app

`hash-gordon-tray` sits in the taskbar, checks new downloads and is not a service: it runs as you,
and only when you start it or turn it on for your logins. Keep the programs built by
`cargo build --release` together and where they are.

```bash
target/release/hash-gordon autostart on
target/release/hash-gordon-tray
```

Its menu opens the settings page and the log, scans now, pauses, turns starting at login on or off
and quits. The top of the menu and the tooltip say why the icon shows what it does and list the newest
files checked. Only one copy runs at a time. Its icon shows Verifying while a file is checked, and otherwise the worst answer of the
last day: failed, unverified, matched or verified. The browser button does the same. The settings page is served to your own computer only, at an address holding a secret
that changes each start. It sets the folders, a publisher's key, the times, and:

- **Also watch where download apps save**: looks each time for the folders set in the desktop,
  LibreWolf, Firefox, Chrome, Chromium, Brave, Edge, Vivaldi, qBittorrent, Transmission and aria2
  settings, and the Telegram, JDownloader and Steam folders under `Downloads`.
  `hash-gordon detect` lists what it finds.
- **Check files online** (`--online`): sends each download's SHA-256 to the three above, and asks the server it came
  from. On unless you turn it off. Software Heritage answers about 120 anonymous questions an hour,
  and shows as unavailable past that.

It looks every 5 seconds and checks a file once it has not changed for 30, leaving hidden, empty and
partly downloaded files alone. With no folder chosen it watches the download folder your desktop
names, else `Downloads`. Subfolders are looked into eight levels down (the setting, or `--depth`; 0
for none), following no links. Only what arrives or changes while the app is running is checked:
what a folder already holds is left alone until you choose "Scan all downloads" from the icon's menu.
`hash-gordon watch --once` checks everything it finds.

Where Windows or the browser marked a file with the address it came from (the `Zone.Identifier`
stream, or the `user.xdg.origin.url` attribute that Chrome sets), the record shows it without its
query, and with online asking on that server is asked about the file. Each result
is one line of `watch.tsv` beside the history. A failed check, a malware indication or a file it
could not check raises an urgent desktop notification, and a pass an ordinary one.

On Linux the icon needs a tray that shows `StatusNotifierItem`s; GNOME needs the `AppIndicator`
extension. Without a window system to look at, `hash-gordon watch` does the same in a terminal and
`hash-gordon-watch` in the background. Where the tray finds nowhere to
put its icon, a notification says so, the watching goes on, and the icon appears if a tray comes.

## What is left beside each download

The background app and the extension write one record file next to each download, named for the
answer: `.app.iso.hg-verified`, `.hg-matched` (also for `CORROBORATED`), `.hg-unverified` or
`.hg-failed`. It holds the time, what each source and the antivirus said, and every hash in the
`SHA256 = ...` form. The file is hidden and its name starts with a dot; turn "Hide the report files"
off to see it, under a name without the dot. `verify` writes a hidden one with `--record`.

```bash
target/release/hash-gordon icons install
```

gives each kind its own icon in the file manager, for your user only; the background app does this
when it starts. On Linux the download also gets an emblem where the file manager reads them
(`gio`, as in Nemo and Caja). Windows shows the icon on the record file, not on the download itself:
that needs a shell extension, which there is not.

A record is a note, not proof. Whoever can write the folder can write one, so a record that came
with a download is worth nothing until the watcher has replaced it.

With scanning on, each download is also given to Microsoft Defender on Windows, or to `clamdscan`
or `clamscan` where installed. A file the antivirus does not pass is `MALWARE`, whatever its hashes
say. Defender is asked only to report: what it does about a threat is still up to its real-time
protection. Scanning with `clamscan` takes many seconds a file.

A checksum list or signature that arrives for a download is used to check it again, and gets no
record of its own.

The settings page turns records, scanning and notices of passes on or off. All three start on. When
many downloads pass at once you get one notice with their number.

## Right-click menu

The installers add **Hash Gordon** to the file manager's right-click menu: **Scan** checks a file or
everything in a folder now and tells you each answer, and **Add folder to watched list** has the app
check what arrives there from then on. `hash-gordon menu install` and `menu remove` do it by hand.

| File manager | Where it shows |
| --- | --- |
| Windows Explorer | A Hash Gordon submenu; on Windows 11 under "Show more options" |
| Dolphin | A Hash Gordon submenu |
| Nautilus (GNOME Files) | Scripts, then Hash Gordon |
| Nemo | Two entries that start with "Hash Gordon:" |
| COSMIC Files 1.0.10 or later | The same two entries, after a restart of the file manager |

COSMIC Files keeps all custom actions in one file, so where you already have your own they are left
alone. Thunar and other file managers get no entry.

## Install

A release has a Windows installer (`...-setup.exe`) and, for Linux, an archive with `install.sh`.
Both install for your user only, register the browser helper, add the app to the Start menu or the
applications menu, start it in the taskbar at login and offer the extension to LibreWolf or Firefox,
which asks you once before adding it. Untick the last two in the Windows installer, or pass
`--no-start` and `--no-extension` to `install.sh` (`/NOSTART` and `/NOEXT` to a silent `setup.exe
/S`). `install.sh --uninstall` and the Windows "Installed apps" list remove it again. The extension
is in a release only when it was signed for it.

## LibreWolf and Firefox extension

The extension checks each finished download the first way it can:

1. **With the app**, registered with `hash-gordon browser install`: as above, with the record file
   and the antivirus scan.
2. **From a dropped folder**: drop your download folder on the extension's setup page. Downloads in
   it are read from disk, with no second request, and compared with checksum lists beside them.
   Browsers give no lasting access to a folder, so keep that tab open and drop the folder again
   after a restart.
3. **By downloading again**: the extension starts the download itself and hashes it as it arrives.
   The server is asked twice. A link that works only once still downloads, unchecked, and so does a
   form submission. "Save Link As" is not covered. It can be turned off on the setup page.

Without the app, a file that differs from what its name held before is marked `FAILED`, and the
extension's window has a button to accept the change. It remembers the last 10,000 names it judged;
older ones are forgotten and count as new if they come again.

Firefox shows the extension nothing from a private window until you allow it: in `about:addons`,
choose Hash Gordon and set "Run in Private Windows" to Allow. Those downloads are then checked like
any other, since the file stays on your computer. The extension lists them in its popup until the
browser closes and does not store them. The app, when installed, records them.

Where nothing independent vouched for a file, paste the SHA-256 shown on its download page into the
popup, which its notice opens, to check the file against it.

On its own it has no antivirus scan, no record files, no signature checks and no folder watching.
It asks online unless you turn that off on its setup page. To try it from a clone:

```bash
scripts/setup-wasm.sh
```

```bash
scripts/build-extension.sh
```

Then open `about:debugging`, choose "This LibreWolf", "Load Temporary Add-on" and pick
`dist/extension/manifest.json`. A temporary add-on is gone when the browser closes: keeping it needs
a signed package.

### Signing the extension

Firefox installs for good only what Mozilla has signed. Signing it as "unlisted" gives you a file
for your own installs, with no store page. It takes Node.js and a free account.

1. Sign in at <https://addons.mozilla.org/developers/> and accept the agreement.
2. Make a key at <https://addons.mozilla.org/developers/addon/api/key/>. It shows a "JWT issuer" and
   a "JWT secret". Treat both as passwords: do not put them in a file, an issue or a chat.
3. Run `scripts/setup-wasm.sh` once, then, with the two values in the environment (`read -rs` keeps them out of the shell history):

   ```bash
   read -rs WEB_EXT_API_KEY && read -rs WEB_EXT_API_SECRET && export WEB_EXT_API_KEY WEB_EXT_API_SECRET
   scripts/sign-extension.sh
   ```

4. In the browser open `about:addons`, choose the gear, "Install Add-on From File", and pick the
   `.xpi` in `dist/`.
5. Register the helper once: `target/release/hash-gordon browser install`.

The id `hash-gordon@hash-gordon` becomes yours on first signing; if someone else holds it, change it
in `extension/manifest.json` and in `crates/hash-gordon-core/src/native.rs`. Each new signing needs a
higher version. The extension takes the workspace's, from `Cargo.toml`, which `scripts/release.sh`
raises. The manifest declares `browsingActivity`, because the extension passes each download's
address to the helper.

The same can run on GitHub: add the two values as the repository secrets `AMO_API_KEY` and
`AMO_API_SECRET`, then run the "Sign the extension" workflow and download its result. GitHub offers
the run button only once the workflow is on the default branch.

The programs themselves are not code-signed, so Windows may warn before first running them.

What none of this does:

- Nothing is held back: you can open a download before it has been checked.
- A change that keeps both size and modification time goes unnoticed by the watcher.
- It does not sit inside the system's own download checks. On Windows that takes a COM library
  registered with the antivirus interfaces, on Linux a service with root rights. The watcher sees a
  file after it is written, wherever in a watched folder that happens.
- A file that neither the system nor the browser marked has no known address.
- There is no macOS startup entry. The Windows icon, startup entry, notification and browser
  registration are not tested on a real desktop, and the installer only under Wine.
- A browser installed as a Flatpak or Snap cannot start the helper.

## Proofs

`proofs/` states the verdict rules in Lean 4 and proves, among others, that a source with another
hash always fails the file, that nothing is `VERIFIED` without a signature, that MD5 and SHA-1 and
the hash databases alone never corroborate, that the order of sources does not matter and that exit
status 0 means verified and not flagged. A test runs the Rust code on every case with up to two
sources and compares each answer with the model's, so the two cannot drift apart unnoticed there.

The proofs are about those rules. They say nothing about reading files, parsing lists, hashing,
signature checking or the network: tests, fuzzing and the other checks are what cover those.

```bash
scripts/setup-lean.sh
scripts/check/lean.sh
```

## License

[Hash Gordon No-AI License 1.0](LICENSE): MIT terms plus a ban on AI training and AI access.
The source is available, but this is not an open source license as the OSI defines it.

By contributing, you license your contribution under the same terms and give the copyright holder
written permission to waive condition 2 for it.
