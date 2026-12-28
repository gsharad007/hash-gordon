One line for each name: its SHA-256, a tab and the name.

```rust
use hash_gordon_core::{Hasher, History, Name};

let name = Name::new("a.bin").expect("a usable name");
let mut history = History::default();
history.remember(name.clone(), &Hasher::default().finish());

assert_eq!(History::parse(&history.to_text()), Ok(history));
```
