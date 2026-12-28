`None` for an empty name or one with a control character.

```rust
use hash_gordon_core::Name;

assert!(Name::new("a.iso").is_some());
assert!(Name::new("two\nlines").is_none());
```
