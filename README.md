# Hash Gordon - Defender of Binary Integrity

Never trust. Independently verify.

## Use

```bash
cargo build --release
target/release/hash-gordon verify app.iso --checksums SHA256SUMS
target/release/hash-gordon verify app.iso --expect <sha256-or-sha512>
```

The exit status is 0 for verified, 1 for failed, 2 for unverified and 3 for an error. Every file name
is remembered with its SHA-256, so the same name with new bytes fails until you pass
`--accept-change`. `--help` lists the options.

What it does not do yet:

- A match proves the file equals what the checksum list says, not who published it. A list from the
  same server as the file proves little: signature checks are not built.
- It reads the file once. It cannot stop the file being changed or run afterwards.
- Versioned names such as `app-1.2.iso` are separate names, so the history only catches a
  replacement under the same name.

## License

[Hash Gordon No-AI License 1.0](LICENSE): MIT terms plus a ban on AI training and AI access.
The source is available, but this is not an open source license as the OSI defines it.

By contributing, you license your contribution under the same terms and give the copyright holder
written permission to waive condition 2 for it.
