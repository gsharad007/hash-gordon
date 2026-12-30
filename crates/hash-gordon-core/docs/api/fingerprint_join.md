The fingerprint holding what each of the parts holds.

```rust
use hash_gordon_core::{Fingerprint, Hasher};

let parts = Hasher::default().split(2).into_iter().map(Hasher::finish);
assert_eq!(Fingerprint::join(parts), Hasher::default().finish());
```
