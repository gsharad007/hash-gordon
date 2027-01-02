The words as the `Exec` line of a desktop entry, or nothing where one cannot be written.

```rust
use hash_gordon_core::exec_value;

let words = ["/opt/hg/tray".to_owned()];
assert_eq!(exec_value(&words).as_deref(), Some("\"/opt/hg/tray\""));
assert_eq!(exec_value(&["a$b".to_owned()]), None);
```
