A value from hex digits whose length fits some algorithm.

```rust
use hash_gordon_core::Digest;

assert!(Digest::parse("900150983cd24fb0d6963f7d28e17f72").is_some());
assert!(Digest::parse("abc").is_none());
```
