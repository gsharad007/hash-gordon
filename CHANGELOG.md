# Changelog

## [Unreleased]

### Added

- The tray icon's tooltip and menu say why it shows its status and list the newest files checked.
- The programs carry the app icon on Windows.
- A Hash Gordon right-click menu scans a file or folder, or adds a folder to the watched ones, in
  Explorer, Dolphin, Nemo, Nautilus and COSMIC Files.
- A notice about an unproven download says where to paste its SHA-256, and opens that place.

### Changed

- The Windows installer starts the app when it is set to start at login, and the Linux script does
  on a desktop.
- The extension takes a pasted SHA-256 for a file that only an unsigned source matched, too.

### Fixed

- A second start says that the app is running, and puts up no second icon.
- The Windows shield no longer shows in place of the app's icon at startup.
- Older report files left beside a download are removed at startup, keeping the newest.

## [0.1.1] - 2027-01-01

### Changed

- One icon, a royal blue and purple shield with a hash, for the tray, windows, notifications,
  installer, menu entries, settings pages and extension. Record file icons take the same shield.
- The tray icon and the browser button show the status: verifying while a check runs, else the
  worst answer of the last day.
- Online checking is on by default in the app and the extension: each download's SHA-256 goes to
  CIRCL, deps.dev and Software Heritage, and its server is asked for checksums. Settings already
  saved with it off stay off.
- The extension popup takes a SHA-256 pasted from a download page and checks the file against it.
- On Windows the settings are a window, not a web page. Both show only what most people choose,
  with the rest under Advanced.
- The app checks only what arrives while it is running. What a folder already holds is left alone
  until you choose "Scan all downloads".
- What the browser extension checks is written to the same log, wherever the file was saved.
- The extension says when a check is taking a while, and lists private downloads until the
  browser closes, without storing them.
- The report beside a download names the file once, at the top, and not on every hash line.
- Report files are hidden and their names start with a dot, on Windows too, unless you untick
  "Hide the report files".

### Fixed

- A first look at a full folder no longer holds back the tray menu or new downloads: files are
  checked one at a time, newest first.
- Open log works on Windows where no program is set to open the log's kind of file.
- What the extension asks online is not kept in the browser's cache.

## [0.1.0] - 2026-12-31

### Added

- A Windows installer and a Linux install script: per user, with the extension and starting in the
  taskbar unless you leave them out.
- The extension checks downloads without the app: from a download folder dropped on its setup page,
  or else by downloading each file a second time. It carries the core library as WebAssembly.
  A changed file can be accepted in its window, and private windows leave nothing behind.
  It remembers the last 10,000 names it judged.
- Waits, programs and reads all have limits: what passes one is reported, not waited for.
- The browser helper is also registered under LibreWolf's own registry key on Windows.
- `hash-gordon-watch`: checks new downloads in the background and reports trouble, started at login
  only after `hash-gordon autostart on`. `hash-gordon watch` does the same in a terminal.
- `hash-gordon-tray`: the same with a taskbar icon, a menu and a local settings page.
- Hashing uses every core on one read of the file, and the sources are asked at the same time.
- A record file beside each download, with every hash, every source and the verdict, its own icon
  in the file manager, a notification for passes and failures, and an antivirus scan. `verify`
  takes `--record` and `--scan`.
- Subfolders are watched too, and the address a download was marked with is noted and, when online,
  asked.
- With `--online`, deps.dev and Software Heritage are asked about the file's SHA-256 too.
- The verdict rules are stated and proved in Lean (`proofs/`), and the code is checked against that
  model on every small case.
- `scripts/sign-extension.sh` and a workflow to have Mozilla sign the extension, which now needs
  Firefox 140.
- Finding where download apps save, with `--detect` or the setting, and `hash-gordon detect`.
- A LibreWolf and Firefox extension, registered with `hash-gordon browser install`.
- The whole check is a library call, `hash_gordon::verify`.
- `hash-gordon verify`: SHA-256 and SHA-512 checks against checksum lists or a given value, and a
  history that fails a changed file.
- Nine hashes in one pass, checksum lists found beside the file, and lookups with CIRCL, PyPI, npm,
  crates.io, GitHub releases and the download's own server, with `--online` and `--url`. Only a signature exits 0; accepted changes are logged.
- `--signature` and `--key`: Minisign and detached OpenPGP signatures over the file or its checksum
  list.
