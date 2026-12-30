Runs one command line, given without the program's name, and reports how it ended. Everything beyond the files it is named comes from `outside`.

```rust
use std::path::Path;

use hash_gordon::{Outside, run};

let report = run(&["--help".into()], &Outside::system(Path::new("hash-gordon")));
assert_eq!(report.code, 0);
```
