Writes the icon for a status beside the history, for windows to read, and gives where it is.

```rust,no_run
use std::path::Path;

let place = hash_gordon::live_icon(Path::new("/data/history.tsv"), hash_gordon::Status::Idle);
assert!(place.ends_with("icons/live.ico"));
```
