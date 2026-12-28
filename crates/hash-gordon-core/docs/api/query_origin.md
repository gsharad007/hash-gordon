Who its answer speaks for.

```rust
use hash_gordon_core::{Hasher, Origin, queries};

let asked = queries(None, &Hasher::default().finish());
let circl = asked.first().expect("a query");

assert_eq!(circl.origin(), Origin::Independent);
```
