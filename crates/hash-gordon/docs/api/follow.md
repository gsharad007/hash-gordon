Shows the status twice a second until `show` says to stop.

```rust
use std::path::Path;

hash_gordon::follow(Path::new("/nonexistent/history.tsv"), &mut |_| false);
```
