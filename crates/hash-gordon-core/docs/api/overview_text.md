The tooltip, the headline and the files, a line each, for the Windows icon to read. A tab stands for the break inside the tooltip.

```rust
use hash_gordon_core::{Overview};

assert_eq!(Overview::of("", 0).text().lines().count(), 2);
```
