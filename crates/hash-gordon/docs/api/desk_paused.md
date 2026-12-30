Whether watching is on hold.

```rust
use std::path::Path;

use hash_gordon::Desk;

let folder = tempfile::tempdir().expect("a folder");
let history = folder.path().join("history.tsv").into_os_string();
let args = ["--history".into(), history];
let desk = Desk::open(&args, Path::new("/opt/tray")).expect("a settings page");

assert!(!desk.paused());
```
