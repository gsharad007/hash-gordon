Runs a command line against this computer: its environment, network, desktop and clock.

```rust
use std::path::Path;

let report = hash_gordon::host(&["--help".into()], Path::new("hash-gordon"));
assert_eq!(report.code, 0);
```
