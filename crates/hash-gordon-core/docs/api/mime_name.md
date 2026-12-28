The icon name of the mark's record files on Linux desktops.

```rust
use hash_gordon_core::{Mark, mime_name};

assert_eq!(mime_name(Mark::Failed), "application-x-hash-gordon-failed");
```
