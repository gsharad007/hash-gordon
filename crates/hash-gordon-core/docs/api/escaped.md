Text made safe to put in HTML.

```rust
use hash_gordon_core::escaped;

assert_eq!(escaped("<a>"), "&lt;a&gt;");
```
