The mark a verdict earns.

```rust
use hash_gordon_core::{Fault, Mark, Verdict};

assert_eq!(Mark::of(Verdict::Failed(Fault::Mismatch)), Mark::Failed);
```
