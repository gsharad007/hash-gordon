Takes the taskbar program's lock, and fails while another one of it holds it.

```rust,no_run
use std::path::Path;

let _alone = hash_gordon::only_tray(Path::new("/data/history.tsv"))?;
# Ok::<(), hash_gordon::Error>(())
```

# Errors

Fails when another one holds the lock, or the lock file cannot be opened.
