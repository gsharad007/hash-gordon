The `hash-gordon` command: reads the file and its checksum list, keeps the history on disk and
prints the verdict. Signatures are checked with `minisign-verify`, or by running `gpgv`. Servers are asked
by running `curl`.

`verify` is the whole check as a library call. `hash-gordon-watch`, the tray program and the browser helper `hash-gordon-host` call it.
