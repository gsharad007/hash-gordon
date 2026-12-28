How its answer compares with the file.

```rust
use hash_gordon_core::{Found, Hasher, Origin, Source, Standing};

let found = Found::Values(Vec::new());
let source = Source { label: "list".to_owned(), origin: Origin::Given, signed: false, found };

assert_eq!(source.standing(&Hasher::default().finish()), Standing::Silent);
```
