Takes these files as seen, so that only a change to one makes it ready.

```rust
use hash_gordon_core::{Moment, Stamp, Tracker};

let held = Stamp { path: "a".to_owned(), size: 1, modified: 1 };
let mut tracker = Tracker::default();
tracker.skip(std::slice::from_ref(&held));
let moment = Moment { now: 9, settle: 0 };
assert!(tracker.observe(moment, vec![held]).is_empty());
```
