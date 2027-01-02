#!/usr/bin/env python3
# usage: scripts/try-mutant.py <file> <old> <new> -- <command>... (a command that fails or runs past an hour catches it)
import subprocess
import sys
from pathlib import Path

TIMEOUT = 3600

USAGE = "usage: scripts/try-mutant.py <file> <old> <new> -- <command>..."
OPERANDS = 3


def main(args: list[str]) -> int:
    if "--" not in args or args.index("--") != OPERANDS:
        sys.exit(USAGE)
    path, old, new = Path(args[0]), args[1], args[2]
    command = args[OPERANDS + 1 :]
    original = path.read_text()
    if original.count(old) != 1:
        sys.exit(f"{old!r} must occur exactly once in {path}")
    path.write_text(original.replace(old, new))
    try:
        result = subprocess.run(
            command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=TIMEOUT
        )
    except subprocess.TimeoutExpired:
        print(f"caught: the command ran past {TIMEOUT}s")
        return 0
    finally:
        path.write_text(original)
    caught = result.returncode != 0
    print("caught" if caught else "MISSED")
    return 0 if caught else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
