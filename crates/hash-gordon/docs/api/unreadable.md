Why a checksum list could not be read.

```rust
use hash_gordon::Unreadable;

assert_eq!(Unreadable::Line(3).to_string(), "line 3 is not a checksum");
```
