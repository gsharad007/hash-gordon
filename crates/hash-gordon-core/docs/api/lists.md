Whether a file beside the download, going by its name, is a checksum list for it.

```rust
use hash_gordon_core::lists;

assert!(lists("SHA256SUMS", "a.iso") && lists("a.iso.sha256", "a.iso"));
assert!(!lists("notes.txt", "a.iso"));
```
