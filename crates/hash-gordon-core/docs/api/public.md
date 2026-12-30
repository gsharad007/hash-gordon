Whether an address is on the public internet: not this machine, a local network or a reserved range.

```rust
use hash_gordon_core::public;

assert!(public("1.1.1.1".parse().expect("an address")));
assert!(!public("127.0.0.1".parse().expect("an address")));
```
