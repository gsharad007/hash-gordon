Whether the log, when it was read, last held for this path an answer that said more than
`UNVERIFIED` about exactly this file.

```rust
use hash_gordon_core::{Stamp, Tracker};

let tracker = Tracker::read("1\tMATCHES\t-\t1\t1\ta\n").unwrap_or_default();
assert!(tracker.decided(&Stamp { path: "a".to_owned(), size: 1, modified: 1 }));
```
