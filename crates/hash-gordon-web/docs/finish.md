Ends the file.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

assert_ne!(check.ask(""), "[]");
```
