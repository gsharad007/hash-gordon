Whether a file of this name is a checksum list for that download.

```rust
use hash_gordon_web::describes;

assert!(describes("a.bin.sha256", "a.bin"));
assert!(!describes("b.txt", "a.bin"));
```
