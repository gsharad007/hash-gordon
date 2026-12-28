The verdict and the history to keep from now on, as JSON.

```rust
use hash_gordon_web::Check;

let mut check = Check::new();
check.update(b"abc");
check.finish("a.bin");

let said = check.judge("").expect("judged");
assert!(said.contains("UNVERIFIED"));
```

# Errors

When the file was not finished, its name is not usable or the history is damaged.
