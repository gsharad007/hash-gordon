The names beside a checksum list or signature that it speaks for, directly or through the list it
signs. Empty for any other file.

```rust
use std::collections::BTreeSet;

use hash_gordon_core::describes;

let names = BTreeSet::from(["a.iso".to_owned(), "a.iso.sha256".to_owned()]);
assert_eq!(describes("a.iso.sha256", &names), BTreeSet::from(["a.iso"]));
```
