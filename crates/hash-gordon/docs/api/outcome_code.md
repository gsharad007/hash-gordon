The exit status: 0 verified, 1 failed or flagged, 2 not verified.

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
assert_eq!(outcome.code(), 2);
```
