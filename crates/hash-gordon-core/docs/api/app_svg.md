The app's own scalable icon for a status.

```rust
use hash_gordon_core::{Status, app_svg};

assert!(app_svg(Status::Idle).starts_with("<svg "));
```
