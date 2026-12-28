Reads what `to_text` wrote. A damaged or cut-off text is an error, never an empty history.

```rust
use hash_gordon_core::{BadLine, History};

assert!(History::parse("").is_ok());
assert_eq!(History::parse("nonsense\n"), Err(BadLine(1)));
```

# Errors

A line that is damaged, cut off or names a file twice gives its number.
