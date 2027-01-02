The app icon as a Windows resource file, which the linker puts inside a program.

```rust
assert_eq!(hash_gordon_core::app_res()[..8], [0, 0, 0, 0, 32, 0, 0, 0]);
```
