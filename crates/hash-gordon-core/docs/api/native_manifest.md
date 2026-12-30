The file that tells a Firefox family browser where the helper is.

```rust
use hash_gordon_core::{NATIVE_NAME, native_manifest};

let manifest = native_manifest("/opt/hash-gordon-host");
assert!(manifest.contains(NATIVE_NAME) && manifest.contains("/opt/hash-gordon-host"));
```
