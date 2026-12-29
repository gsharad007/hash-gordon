Why the browser could not be answered. Its `Display` is what is thrown.

```rust
let damaged = hash_gordon_web::forgotten("not a history\n", "a.zip");
assert_eq!(damaged, Err(hash_gordon_web::Error::Damaged(1)));
```
