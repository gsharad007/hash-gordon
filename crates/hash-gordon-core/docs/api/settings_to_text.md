The file as written.

```rust
use hash_gordon_core::Settings;

let settings = Settings::default();
assert_eq!(Settings::parse(&settings.to_text()), Some(settings));
```
