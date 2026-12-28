The file manager emblem for the mark, where one helps.

```rust
use hash_gordon_core::Mark;

assert_eq!(Mark::Failed.emblem(), Some("emblem-important"));
assert_eq!(Mark::Unverified.emblem(), None);
```
