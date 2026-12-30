Compares with a checksum list that was found beside the file.

```rust
use hash_gordon_core::{Hashed, Hasher, History, Name};

let mut hasher = Hasher::default();
hasher.update(b"abc");
let name = Name::new("a.bin").expect("a usable name");

let mut hashed = Hashed::new(hasher.finish(), name);
hashed.listed("SHA256SUMS", b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a.bin\n");
assert_eq!(hashed.judge(&mut History::default()).word, "MATCHES");
```
