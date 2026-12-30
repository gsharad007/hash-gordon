Whether a file name is one of these record files, which are never checked or read.

```rust
use hash_gordon_core::is_record;

assert!(is_record("a.iso.hg-verified"));
assert!(!is_record("a.iso"));
```
