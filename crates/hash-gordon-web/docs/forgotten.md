The history without what was remembered under `name`.

```rust
use hash_gordon_web::forgotten;

assert_eq!(forgotten("", "a.bin"), Ok(String::new()));
assert!(forgotten("nonsense\n", "a.bin").is_err());
```

# Errors

When the history is damaged.
