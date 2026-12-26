# Changelog

## [Unreleased]

### Added

- `hash-gordon-watch`: checks new downloads in the background and reports trouble, started at login
  only after `hash-gordon autostart on`. `hash-gordon watch` does the same in a terminal.
- The whole check is a library call, `hash_gordon::verify`.
- `hash-gordon verify`: SHA-256 and SHA-512 checks against checksum lists or a given value, and a
  history that fails a changed file.
- Nine hashes in one pass, checksum lists found beside the file, and lookups with CIRCL, PyPI, npm,
  crates.io, GitHub releases and the download's own server, with `--online` and `--url`. Only a signature exits 0; accepted changes are logged.
- `--signature` and `--key`: Minisign and detached OpenPGP signatures over the file or its checksum
  list.
