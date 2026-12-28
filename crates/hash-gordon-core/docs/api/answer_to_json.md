The message as sent.

```rust
use hash_gordon_core::{Answer, Hashed, Hasher, History, Name};

let name = Name::new("a.bin").expect("a usable name");
let hashed = Hashed::new(Hasher::default().finish(), name);
let answer: Answer = hashed.judge(&mut History::default());
assert!(answer.to_json().contains(r#""word":"UNVERIFIED""#));
```
