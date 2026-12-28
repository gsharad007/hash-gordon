One of the hashes as hex digits.

```rust
use hash_gordon_core::{Algorithm, Hasher};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let sha256 = hasher.finish().hex(Algorithm::Sha256);
assert_eq!(sha256, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
```
