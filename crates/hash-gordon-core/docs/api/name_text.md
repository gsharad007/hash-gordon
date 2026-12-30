The name itself.

```rust
use hash_gordon_core::Name;

let name = Name::new("a.iso").expect("a usable name");
assert_eq!(name.text(), "a.iso");
```
