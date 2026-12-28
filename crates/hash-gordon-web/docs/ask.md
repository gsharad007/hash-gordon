The addresses to ask online, as a JSON array; nothing is asked without this.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

assert!(check.ask("https://example.org/a.bin").contains("a.bin.sha256"));
```
