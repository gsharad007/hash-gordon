The fingerprint of all the pieces, in order.

```rust
use hash_gordon_core::{Algorithm, Hasher};

let sha256 = Hasher::default().finish().hex(Algorithm::Sha256);
assert!(sha256.starts_with("e3b0c442"));
```
