The name of the record file kept beside the named download.

```rust
use hash_gordon_core::Mark;

assert_eq!(Mark::Failed.record("a.iso"), "a.iso.hg-failed");
```
