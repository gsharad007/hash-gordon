Whether a file of this name could be a checksum list or signature of others.

```rust
use hash_gordon_core::may_describe;

assert!(may_describe("SHA256SUMS"));
assert!(!may_describe("photo.jpg"));
```
