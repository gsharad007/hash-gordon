Whether any source knows the file as harmful. This is apart from whether its bytes are right.

```rust
use hash_gordon_core::{Found, Origin, Source, flagged};

let (label, origin) = ("service".to_owned(), Origin::Independent);
let source = Source { label, origin, signed: false, found: Found::Malicious };
assert!(flagged(&[source]));
assert!(!flagged(&[]));
```
