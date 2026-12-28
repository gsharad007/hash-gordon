The values a checksum list publishes for the file `name`, in GNU, BSD or bare-hash form. Any line that is none of these is an error.

```rust
use hash_gordon_core::{BadLine, listed};

let found = listed("900150983cd24fb0d6963f7d28e17f72  a.bin\n", "a.bin").map(|found| found.len());
assert_eq!(found, Ok(1));
assert_eq!(listed("junk", "a.bin"), Err(BadLine(1)));
```

# Errors

A line that cannot be read gives its number.
