Reads it from what a log holds for the day before `now`.

```rust
use hash_gordon_core::{Overview, Status};

let seen = Overview::of("9\tFAILED\t-\t1\t2\ta.zip\n", 10);
assert_eq!((seen.status, seen.recent.as_slice()), (Status::Failed, &["FAILED  a.zip".to_owned()][..]));
```
