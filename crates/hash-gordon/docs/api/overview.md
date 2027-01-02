The status, why it is that, and the newest files behind it.

```rust,no_run
use std::path::Path;

let seen = hash_gordon::overview(Path::new("/data/history.tsv"));
println!("{}", seen.headline());
```
