Reads the options and starts serving the settings page to this computer only.

```rust
use std::path::Path;

use hash_gordon::Desk;

let folder = tempfile::tempdir().expect("a folder");
let history = folder.path().join("history.tsv").into_os_string();
let args = ["--history".into(), history];
let desk = Desk::open(&args, Path::new("/opt/tray")).expect("a settings page");

assert!(desk.page.starts_with("http://127.0.0.1:"));
```

# Errors

When an option is wrong or no local port can be had.
