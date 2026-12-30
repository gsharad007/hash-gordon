The body of the reply to the address of this number.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

check.ask("");
check.answered(0, r#"{"KnownMalicious": 1}"#);
assert!(check.judge("").expect("judged").contains("MALWARE"));
```
