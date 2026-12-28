This computer: its environment, network, desktop and clock.

```rust
use std::path::Path;

use hash_gordon::Outside;

let outside = Outside::system(Path::new("/opt/hash-gordon"));
assert_eq!(outside.program, Path::new("/opt/hash-gordon"));
```
