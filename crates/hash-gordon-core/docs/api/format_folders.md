The folders a settings file names. Relative paths, a whole drive and the home folder itself are left out.

```rust
use hash_gordon_core::Format;

let folders = Format::Aria2.folders("dir=/home/user/incoming", "/home/user");
assert_eq!(folders, ["/home/user/incoming"]);
```
