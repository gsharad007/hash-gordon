Whether the last line the log held for this path was an error, when the log was read.

```rust
use hash_gordon_core::Tracker;

let tracker = Tracker::read("1\tERROR\t-\t1\t1\ta\n").unwrap_or_default();
assert!(tracker.failed("a") && !tracker.failed("b"));
```
