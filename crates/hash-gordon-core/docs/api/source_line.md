One line on what a source said about the file, with control characters blanked.

```rust
use hash_gordon_core::{Found, Hasher, Origin, Source, source_line};

let found = Found::Values(Vec::new());
let source = Source { label: "list".to_owned(), origin: Origin::Given, signed: false, found };

let line = source_line(&source, &Hasher::default().finish());
assert_eq!(line, "source list: has nothing on it\n");
```
