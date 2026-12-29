Installs or removes the icons that file managers show for record files, for this user.

```rust,no_run
let said = hash_gordon::file_icons(hash_gordon::Change::Install).expect("installed");
assert!(said.starts_with("record file icons installed"));
```

# Errors

When there is no home folder, or a file or registry key cannot be written.
