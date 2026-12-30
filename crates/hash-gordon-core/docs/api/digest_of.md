A value from hex digits of the named algorithm.

```rust
use hash_gordon_core::{Algorithm, Digest};

assert!(Digest::of(Algorithm::Md5, "900150983cd24fb0d6963f7d28e17f72").is_some());
assert!(Digest::of(Algorithm::Sha256, "900150983cd24fb0d6963f7d28e17f72").is_none());
```
