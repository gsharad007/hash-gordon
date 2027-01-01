The app's own icon for a status as a Windows icon file, at 16, 32 and 48 pixels.

```rust
use hash_gordon_core::{Status, app_ico};

assert_eq!(app_ico(Status::Idle)[..6], [0, 0, 1, 0, 3, 0]);
```
