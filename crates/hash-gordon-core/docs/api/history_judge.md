Judges a file against its published values and what `name` held before.

```rust
use hash_gordon_core::{Claim, Hasher, History, Name, Signed, Verdict, Why};

let name = Name::new("a.bin").expect("a usable name");
let claim = Claim { name, sources: Vec::new(), accept_change: false, signed: Signed::Nothing };
let verdict = History::default().judge(&claim, &Hasher::default().finish());
assert_eq!(verdict, Verdict::Unverified(Why::FirstSeen));
```
