The SHA-256 remembered under this name, when the file's differs from it.

```rust
use hash_gordon_core::{Hasher, History, Name};

let name = Name::new("a.bin").expect("a usable name");
let mut history = History::default();
history.remember(name.clone(), &Hasher::default().finish());

let mut other = Hasher::default();
other.update(b"new");
assert!(history.replaced(&name, &other.finish()).is_some());
assert!(history.replaced(&name, &Hasher::default().finish()).is_none());
```
