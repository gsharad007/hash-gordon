Feeds the next piece of the file.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();

check.update(b"ab");
check.update(b"c");
check.finish("a.bin");
assert!(check.judge("").expect("judged").contains("ba7816bf"));
```
