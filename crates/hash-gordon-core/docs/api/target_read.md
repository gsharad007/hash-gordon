Reads a plain `https://` address: no user name, password or unusual character in the server part.

```rust
use hash_gordon_core::Target;

let target = Target::read("https://example.org:8443/a").expect("an https address");
assert_eq!((target.host.as_str(), target.port), ("example.org", 8443));
```
