Reads one message.

```rust
use hash_gordon_core::Message;

assert_eq!(Message::parse(br#"{"type":"status"}"#), Some(Message::Status));
assert_eq!(Message::parse(b"{}"), None);
```
