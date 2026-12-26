# Changelog

## [Unreleased]

### Added

- `hash-gordon verify`: SHA-256 and SHA-512 checks against checksum lists or a given value, and a
  history that fails a changed file.
- Nine hashes in one pass, checksum lists found beside the file, and lookups with CIRCL, PyPI, npm,
  crates.io, GitHub releases and the download's own server, with `--online` and `--url`. Only a signature exits 0; accepted changes are logged.
- `--signature` and `--key`: Minisign and detached OpenPGP signatures over the file or its checksum
  list.
