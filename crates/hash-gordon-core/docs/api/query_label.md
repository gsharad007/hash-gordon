What to call it in a report.

```rust
use hash_gordon_core::{Hasher, queries};

let asked = queries(None, &Hasher::default().finish());
let circl = asked.first().expect("a query");

assert_eq!(circl.label(), "CIRCL hashlookup");
```
