What the tray icon shows now, from the settings, the checks under way and the log.

```rust
use std::path::Path;

assert_eq!(hash_gordon::status(Path::new("/nonexistent/history.tsv")), hash_gordon::Status::Idle);
```
