Rebuilds what is dealt with from the log. An unfinished last line is passed over.

```rust
use hash_gordon_core::Tracker;

let tracker = Tracker::read("1\tMATCHES\t-\t3\t1\t/d/a\n").expect("a whole log");
assert!(tracker.checked("/d/a").is_some());
```

# Errors

The number of a damaged line.
