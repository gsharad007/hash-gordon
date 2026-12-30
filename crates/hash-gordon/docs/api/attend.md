Watches as `watch` does, acting on the menu's events between looks.

```rust,no_run
use std::path::Path;
use std::sync::mpsc::channel;

use hash_gordon::{Desk, Hooks, Outside, attend};

let program = Path::new("/opt/hash-gordon-tray");
let desk = Desk::open(&[], program).expect("a settings page");
let (_events, heard) = channel();
let hooks = Hooks { open: &hash_gordon::open, changed: &|| {} };
let report = attend((&desk, &heard), &[], (&Outside::system(program), &hooks));
println!("{}", report.text);
```
