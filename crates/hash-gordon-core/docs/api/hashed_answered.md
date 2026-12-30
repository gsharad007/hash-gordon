Takes the reply to the question of this number: a body, nothing there, or why it failed.

```rust
use hash_gordon_core::{Hashed, Hasher, History, Name};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let name = Name::new("a.bin").expect("a usable name");

let mut hashed = Hashed::new(hasher.finish(), name);
hashed.ask(None);
hashed.answered(0, Ok(Some(r#"{"KnownMalicious": "yes"}"#)));
assert_eq!(hashed.judge(&mut History::default()).word, "MALWARE");
```
