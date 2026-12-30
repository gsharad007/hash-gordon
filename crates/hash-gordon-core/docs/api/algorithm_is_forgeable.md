Whether a second file with the same value can be made on purpose.

```rust
use hash_gordon_core::Algorithm;

assert!(Algorithm::Md5.is_forgeable());
assert!(!Algorithm::Sha256.is_forgeable());
```
