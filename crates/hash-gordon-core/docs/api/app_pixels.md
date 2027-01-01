The app's own icon as `side` by `side` pixels, each red, green, blue and alpha, in the colour and sign of the status.

```rust
use hash_gordon_core::{Status, app_pixels};

assert_eq!(app_pixels(16, Status::Idle).len(), 256);
```
