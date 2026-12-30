Keeps a helper program from opening a console window on Windows.

```rust
use std::process::Command;

let mut command = Command::new("gpg");
hash_gordon::quiet(&mut command);
assert!(command.get_envs().any(|(name, value)| name == "HASH_GORDON_ALERT" && value.is_none()));
```
