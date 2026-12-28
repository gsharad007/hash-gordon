The algorithm written under this name, ignoring case.

```rust
use hash_gordon_core::Algorithm;

assert_eq!(Algorithm::named("SHA256"), Some(Algorithm::Sha256));
assert_eq!(Algorithm::named("crc32"), None);
```
