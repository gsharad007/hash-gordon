Whether this is an HTTP or HTTPS address.

```rust
use hash_gordon_core::web_address;

assert!(web_address("https://example.org"));
assert!(!web_address("file:///etc/passwd"));
```
