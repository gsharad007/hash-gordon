#!/usr/bin/env python3
# usage: scripts/examples.py <file.rs>... (lists each public function whose documentation has no example)
import re
import sys
from pathlib import Path

PUBLIC = re.compile(r"\s*pub (?:const |async |unsafe )*fn (\w+)")
INCLUDED = re.compile(r'\s*#\[doc = include_str!\("([^"]+)"\)\]')
EXAMPLE = re.compile(r"^\s*(?:/// )?```rust(?:,no_run|,should_panic)?\s*$", re.MULTILINE)


def above(lines: list[str], at: int) -> list[str]:
    start = at
    while start > 0 and lines[start - 1].lstrip().startswith(("#[", "///")):
        start -= 1
    return lines[start:at]


def shown(doc: list[str], folder: Path) -> str:
    included = [found[1] for line in doc if (found := INCLUDED.match(line))]
    return "\n".join([*doc, *((folder / one).read_text() for one in included)])


def missing(source: Path) -> list[str]:
    lines = source.read_text().splitlines()
    public = [(at, found[1]) for at, line in enumerate(lines) if (found := PUBLIC.match(line))]
    bare = [(at, name) for at, name in public if not EXAMPLE.search(shown(above(lines, at), source.parent))]
    return [f"{source}:{at + 1}: {name} has no example" for at, name in bare]


def main(paths: list[str]) -> int:
    found = [line for path in paths for line in missing(Path(path))]
    for line in found:
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
