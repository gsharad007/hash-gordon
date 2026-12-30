Verifies one file and remembers it. This is what the command line and the watcher call.

```rust
use hash_gordon::{Request, verify};

let folder = tempfile::tempdir().expect("a folder");
let file = folder.path().join("a.bin");
std::fs::write(&file, "abc").expect("written");
let history = Some(folder.path().join("history.tsv"));
let request = Request { file, history, ..Request::default() };
let outcome = verify(&request, &|_| None, &|_| Ok(None)).expect("read");
assert_eq!(outcome.code(), 2);
```

# Errors

When the file, a list, a key or the history cannot be read, or the request does not hold together.
