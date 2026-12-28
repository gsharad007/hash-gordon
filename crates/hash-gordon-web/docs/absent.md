The server of this number has nothing on the file.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

check.ask("");
check.absent(0);
assert!(check.judge("").expect("judged").contains("has nothing on it"));
```
