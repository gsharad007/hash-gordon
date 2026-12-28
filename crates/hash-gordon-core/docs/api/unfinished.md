Whether a file, going by its name and its neighbours, is hidden or still being downloaded.

```rust
use std::collections::BTreeSet;

use hash_gordon_core::unfinished;

let folder = BTreeSet::from(["a.iso.part".to_owned()]);
assert!(unfinished("a.iso", &folder));
assert!(!unfinished("b.iso", &folder));
```
