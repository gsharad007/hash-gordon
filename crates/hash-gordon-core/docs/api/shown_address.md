The address without its user name, query and fragment, which often hold secrets.

```rust
use hash_gordon_core::shown_address;

let shown = shown_address("https://user:pass@example.org/a?token=1");
assert_eq!(shown, "https://example.org/a");
```
