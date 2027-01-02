#!/usr/bin/env python3
# usage: scripts/requirements.py needs <package>... (prints the locked entries of the packages and all they need)
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

LOCK = "quality/requirements.txt"
USAGE = "usage: scripts/requirements.py needs <package>..."
LEAST_ARGS = 2
PINNED = re.compile(r"^([A-Za-z0-9][A-Za-z0-9._-]*)==")
VIA = re.compile(r"^\s+#\s+(?:via\s+)?([A-Za-z0-9][A-Za-z0-9._-]*)\s*$")


@dataclass
class Entry:
    lines: list[str] = field(default_factory=list[str])
    via: set[str] = field(default_factory=set[str])


def normal(name: str) -> str:
    return re.sub(r"[-_.]+", "-", name).lower()


def entries(text: str) -> dict[str, Entry]:
    found: dict[str, Entry] = {}
    current: Entry | None = None
    for line in text.splitlines():
        pinned = PINNED.match(line)
        if pinned:
            current = found.setdefault(normal(pinned[1]), Entry())
            current.lines.append(line)
        elif current is None:
            continue
        elif line.lstrip().startswith("--hash="):
            current.lines.append(line)
        elif via := VIA.match(line):
            current.via.add(normal(via[1]))
    return found


def needs(text: str, packages: list[str]) -> str:
    found = entries(text)
    wanted = {normal(name) for name in packages}
    for name in packages:
        if normal(name) not in found:
            refused = f"{name} is not in {LOCK}"
            raise ValueError(refused)
    grew = True
    while grew:
        more = {name for name, entry in found.items() if name not in wanted and entry.via & wanted}
        wanted |= more
        grew = bool(more)
    return "".join(line + "\n" for name, entry in found.items() if name in wanted for line in entry.lines)


def run(args: list[str], text: str) -> tuple[str, int]:
    if len(args) < LEAST_ARGS or args[0] != "needs":
        return USAGE, 2
    try:
        return needs(text, args[1:]), 0
    except ValueError as refused:
        return str(refused), 1


def main() -> int:
    output, status = run(sys.argv[1:], Path(LOCK).read_text())
    print(output, end="" if status == 0 else "\n")
    return status


if __name__ == "__main__":
    sys.exit(main())
