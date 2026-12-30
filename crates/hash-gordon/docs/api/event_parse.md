The event a word names.

```rust
use hash_gordon::Event;

assert_eq!(Event::parse("quit"), Some(Event::Quit));
assert_eq!(Event::parse("dance"), None);
```
