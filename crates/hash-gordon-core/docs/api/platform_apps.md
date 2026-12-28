Where the apps known to download keep their settings, below the home folder.

```rust
use hash_gordon_core::Platform;

assert!(Platform::Linux.apps().iter().any(|app| app.name == "LibreWolf"));
```
