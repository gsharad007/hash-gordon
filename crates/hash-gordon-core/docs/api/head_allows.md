Whether the request names this server as its host and carries the secret. A page of another site can do neither.

```rust
use hash_gordon_core::Head;

let head = Head::read("GET /secret HTTP/1.1\r\nHost: h:1\r\n\r\n").expect("a request");
assert!(head.allows("h:1", "secret"));
assert!(!head.allows("h:1", "guess"));
```
