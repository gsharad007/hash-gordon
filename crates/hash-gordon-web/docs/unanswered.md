Why the address of this number could not be asked.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

check.ask("");
check.unanswered(0, "offline");
assert!(check.judge("").expect("judged").contains("unavailable: offline"));
```
