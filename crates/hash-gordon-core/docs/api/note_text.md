The record: comment lines, then every hash in the tagged form that checksum tools read.

```rust
use hash_gordon_core::{Hasher, Note};

let file = Hasher::default().finish();
let note = Note { name: "a.bin", word: "MATCHES", reason: "why", at: 0, details: &[], file: &file };
assert!(note.text().contains("# status: MATCHES - why\n"));
```
