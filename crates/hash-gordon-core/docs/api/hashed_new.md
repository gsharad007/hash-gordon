Starts from the hashes of the file.

```rust
use hash_gordon_core::{Hashed, Hasher, History, Name};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let name = Name::new("a.bin").expect("a usable name");

let answer = Hashed::new(hasher.finish(), name).judge(&mut History::default());
assert_eq!(answer.word, "UNVERIFIED");
```
