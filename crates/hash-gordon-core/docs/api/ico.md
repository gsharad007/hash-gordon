A Windows icon file for the mark.

```rust
use hash_gordon_core::{Mark, ico};

assert_eq!(ico(Mark::Failed)[..4], [0, 0, 1, 0]);
```
