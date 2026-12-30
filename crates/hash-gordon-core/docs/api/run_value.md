A Windows `Run` registry value for this command, or `None` when a word cannot be quoted safely.

```rust
use hash_gordon_core::run_value;

let value = run_value(&["tray".to_owned(), "a b".to_owned()]);
assert_eq!(value.as_deref(), Some("\"tray\" \"a b\""));
```
