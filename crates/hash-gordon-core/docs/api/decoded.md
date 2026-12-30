The pairs of a submitted form, or `None` when it is not well formed.

```rust
use hash_gordon_core::decoded;

let pairs = decoded("name=a+b%21").expect("well formed");
assert_eq!(pairs, [("name".to_owned(), "a b!".to_owned())]);
```
