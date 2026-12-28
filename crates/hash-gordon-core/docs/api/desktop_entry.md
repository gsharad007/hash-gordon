A Linux autostart file running this command, or `None` when a word cannot be quoted safely.

```rust
use hash_gordon_core::desktop_entry;

let entry = desktop_entry(&["/opt/tray".to_owned()]).expect("a plain path");
assert!(entry.contains("Exec=\"/opt/tray\"\n"));
assert_eq!(desktop_entry(&["a%b".to_owned()]), None);
```
