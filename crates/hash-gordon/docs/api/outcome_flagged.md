Whether a source knows the file as harmful.

```rust
use hash_gordon::{Left, Outcome};
use hash_gordon_core::{Hasher, Verdict, Why};

let outcome = Outcome {
    name: "a.bin".to_owned(),
    file: Hasher::default().finish(),
    sources: Vec::new(),
    verdict: Verdict::Unverified(Why::FirstSeen),
    replaced: None,
    left: Left { signature: false, online: false },
};
assert!(!outcome.flagged());
```
