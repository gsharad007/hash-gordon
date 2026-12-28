Takes the next piece of the file.

```rust
use hash_gordon_core::Hasher;

let (mut pieces, mut whole) = (Hasher::default(), Hasher::default());
pieces.update(b"ab");
pieces.update(b"c");
whole.update(b"abc");
assert_eq!(pieces.finish(), whole.finish());
```
