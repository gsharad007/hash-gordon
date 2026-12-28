Compares with a checksum list found beside the file.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

check.listed("SHA256SUMS", b"900150983cd24fb0d6963f7d28e17f72  a.bin\n");
assert!(check.judge("").expect("judged").contains("source SHA256SUMS"));
```
