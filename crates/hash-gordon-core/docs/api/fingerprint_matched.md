The strongest algorithm under which the file has this value.

```rust
use hash_gordon_core::{Algorithm, Digest, Hasher};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let published = Digest::parse("900150983cd24fb0d6963f7d28e17f72").expect("hex of a known length");
assert_eq!(hasher.finish().matched(&published), Some(Algorithm::Md5));
```
