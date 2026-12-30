Whether the file must not be used or remembered.

```rust
use hash_gordon_core::{Fault, Verdict};

assert!(Verdict::Failed(Fault::Mismatch).is_failure());
assert!(!Verdict::Corroborated.is_failure());
```
