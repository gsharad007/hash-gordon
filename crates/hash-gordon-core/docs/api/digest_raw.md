A value from the bytes of the named algorithm.

```rust
use hash_gordon_core::{Algorithm, Digest};

assert!(Digest::raw(Algorithm::Md5, vec![0; 16]).is_some());
assert!(Digest::raw(Algorithm::Md5, vec![0; 15]).is_none());
```
