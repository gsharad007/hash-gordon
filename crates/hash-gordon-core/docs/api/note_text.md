The record: comment lines, then every hash on a line of its own, under the name of its kind.

```rust
use hash_gordon_core::{Hasher, Note};

let file = Hasher::default().finish();
let note = Note { name: "a.bin", word: "MATCHES", reason: "why", at: 0, details: &[], file: &file };
assert!(note.text().contains("# status: MATCHES - why\n"));
```
