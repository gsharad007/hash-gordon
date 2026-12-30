Scans a file with Microsoft Defender on Windows, else with `ClamAV` if it is there.

```rust,no_run
use std::path::Path;

use hash_gordon::{Scan, antivirus};

let said = antivirus(Path::new("download.iso"));
assert_ne!(said, Scan::Flagged("ClamAV".to_owned()));
```
