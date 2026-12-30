Drops what was remembered under `name`, so the next file of that name is new.

```rust
use hash_gordon_core::{Hasher, History, Name};

let name = Name::new("a.bin").expect("a usable name");
let mut history = History::default();
history.remember(name.clone(), &Hasher::default().finish());

history.forget(&name);
assert_eq!(history, History::default());
```
