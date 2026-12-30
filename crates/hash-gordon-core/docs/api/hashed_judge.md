The verdict, told as the helper tells it; a file that does not fail is remembered.

```rust
use hash_gordon_core::{Hashed, Hasher, History, Name};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let name = Name::new("a.bin").expect("a usable name");

let mut history = History::default();
let answer = Hashed::new(hasher.finish(), name).judge(&mut history);
assert!(!answer.alarm);
assert!(history.to_text().contains(&answer.sha256));
```
