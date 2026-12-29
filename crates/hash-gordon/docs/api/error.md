What stopped a command or a check. Its `Display` is the message a person is shown.

```rust
let full = hash_gordon::Error::AlreadyWatching;
assert_eq!(full.to_string(), "a watcher is already running");
```
