Reads the lines before the body.

```rust
use hash_gordon_core::Head;

let head = Head::read("GET /page HTTP/1.1\r\nHost: h:1\r\n\r\n").expect("a request");
assert_eq!((head.method.as_str(), head.host.as_str()), ("GET", "h:1"));
```
