The line as written.

```rust
use hash_gordon_core::{Record, Stamp};

let stamp = Stamp { path: "/d/a".to_owned(), size: 3, modified: 1 };
let record = Record { at: 1, word: "MATCHES".to_owned(), sha256: "-".to_owned(), stamp };

assert_eq!(record.line(), "1\tMATCHES\t-\t3\t1\t/d/a\n");
```
