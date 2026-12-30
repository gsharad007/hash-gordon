Reads the body of the answer, or `None` when the server has no such page.

```rust
use hash_gordon_core::{Found, Hasher, queries};

let asked = queries(None, &Hasher::default().finish());
let circl = asked.first().expect("a query");

assert_eq!(circl.answer(None), Found::Values(Vec::new()));
```
