The questions to ask about a file, with its download address when known.

```rust
use hash_gordon_core::{Hasher, Origin, queries};

let asked = queries(None, &Hasher::default().finish());
assert_eq!(asked.len(), 3);
assert!(asked.iter().all(|query| query.origin() == Origin::Independent));
```
