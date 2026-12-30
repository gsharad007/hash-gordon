The page.

```rust
use hash_gordon_core::{Page, Settings};

let settings = Settings::default();
let page = Page { settings: &settings, watched: &[], recent: &[], autostart: false, said: "Saved" };
assert!(page.html().contains("Saved"));
```
