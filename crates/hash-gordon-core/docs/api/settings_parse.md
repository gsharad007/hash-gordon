Reads a settings file. An unknown or wrongly typed field is refused, so that a typo never switches something off.

```rust
use hash_gordon_core::Settings;

let settings = Settings::parse(r#"{"interval": 9}"#).expect("understood");
assert_eq!(settings.interval, 9);
assert_eq!(Settings::parse("[]"), None);
```
