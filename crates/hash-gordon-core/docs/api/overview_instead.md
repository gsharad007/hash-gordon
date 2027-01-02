The same files under a status that the log does not hold, such as paused.

```rust
use hash_gordon_core::{Overview, Status};

assert_eq!(Overview::of("", 0).instead(Status::Paused).status, Status::Paused);
```
