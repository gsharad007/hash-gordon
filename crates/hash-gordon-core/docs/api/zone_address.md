The address in a Windows Zone.Identifier stream that says where a file was downloaded from.

```rust
use hash_gordon_core::zone_address;

let zone = "[ZoneTransfer]\nHostUrl=https://example.org/a\n";
assert_eq!(zone_address(zone), Some("https://example.org/a"));
```
