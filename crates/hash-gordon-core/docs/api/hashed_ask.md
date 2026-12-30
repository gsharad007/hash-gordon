The questions to put online, by the hash and by the address the file came from.

```rust
use hash_gordon_core::{Hashed, Hasher, Name};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let name = Name::new("a.bin").expect("a usable name");

let mut hashed = Hashed::new(hasher.finish(), name);
assert_eq!(hashed.ask(None).len(), 3);
assert!(hashed.ask(Some("https://example.org/a.bin")).len() > 3);
```
