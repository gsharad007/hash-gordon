Records what `name` holds now.

```rust
use hash_gordon_core::{Hasher, History, Name};

let name = Name::new("a.bin").expect("a usable name");
let mut history = History::default();
history.remember(name.clone(), &Hasher::default().finish());

assert!(history.to_text().ends_with("\ta.bin\n"));
```
