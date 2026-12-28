Runs the taskbar icon and the watching behind it until Quit is chosen. A report with code 3 says why
it could not start.

```rust
let report = hash_gordon_tray::start(&["--nonsense".into()]);
assert_eq!(report.code, 3);
```
