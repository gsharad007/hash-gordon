The worst of the newest answers, per file, that a log holds for the day before `now`.

```rust
use hash_gordon_core::Status;

let log = "9\tFAILED\t-\t1\t2\ta.zip\n";
assert_eq!(Status::recent(log, 10), Status::Failed);
```
