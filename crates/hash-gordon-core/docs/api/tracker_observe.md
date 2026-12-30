Takes what a scan found and returns the files that are now ready to check, each once until it changes.

```rust
use hash_gordon_core::{Moment, Stamp, Tracker};

let stamp = Stamp { path: "/d/a".to_owned(), size: 3, modified: 1 };
let (mut tracker, moment) = (Tracker::default(), Moment { now: 0, settle: 0 });
assert!(tracker.observe(moment, vec![stamp.clone()]).is_empty());
assert_eq!(tracker.observe(moment, vec![stamp.clone()]), [stamp]);
```
