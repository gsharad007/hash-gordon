Answers a browser's messages until it closes the pipe. Each is a length in the machine's byte order and then JSON.

```rust
use std::path::Path;

use hash_gordon::{Outside, converse};

let message = br#"{"type":"status"}"#;
let mut from = u32::try_from(message.len()).expect("short").to_ne_bytes().to_vec();
from.extend_from_slice(message);
let mut to = Vec::new();
converse(&mut from.as_slice(), &mut to, &Outside::system(Path::new("host"))).expect("answered");
assert!(String::from_utf8_lossy(&to).contains("READY"));
```

# Errors

When the pipe breaks.
