The status and why, cut to what a taskbar tooltip takes.

```rust
use hash_gordon_core::{Overview};

assert!(Overview::of("", 0).tooltip().starts_with("Hash Gordon: Ready\n"));
```
