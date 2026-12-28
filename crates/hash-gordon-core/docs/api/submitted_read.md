Reads the form. A field it does not know is refused.

```rust
use hash_gordon_core::Submitted;

let sent = Submitted::read("interval=9&autostart=on").expect("understood");
assert_eq!(sent.settings.interval, 9);
assert!(sent.autostart);
```
