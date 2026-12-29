What is wrong with the words of a command. Its `Display` is the message a person is shown.

```rust
use hash_gordon::{Error, Usage};

let told = Error::from(Usage::NoValue("--key".to_owned()));
assert_eq!(told.to_string(), "--key needs a value");
```
