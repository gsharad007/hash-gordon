#!/usr/bin/env python3
# usage: python3 scripts/test_mutants.py
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
FAKE_CARGO = """#!/bin/sh
while [ "$1" != --output ]; do shift; done
mkdir -p "$2/mutants.out"
printf '%s' "$SURVIVORS" > "$2/mutants.out/missed.txt"
exit "$STATUS"
"""


def checked(status: int, survivors: str) -> int:
    with tempfile.TemporaryDirectory() as made:
        repo = Path(made)
        (repo / "scripts/check").mkdir(parents=True)
        shutil.copy(SCRIPTS / "lib.sh", repo / "scripts/lib.sh")
        shutil.copy(SCRIPTS / "check/mutants.sh", repo / "scripts/check/mutants.sh")
        (repo / "Cargo.toml").touch()
        (repo / "quality").mkdir()
        (repo / "quality/mutants.txt").write_text("held\\n")
        cargo = repo / "cargo"
        cargo.write_text(FAKE_CARGO)
        cargo.chmod(0o755)
        subprocess.run(["git", "init", "-q", made], check=True, timeout=60)
        path = os.pathsep.join([made, os.environ["PATH"]])
        env = os.environ | {"PATH": path, "STATUS": str(status), "SURVIVORS": survivors}
        run = subprocess.run(
            ["bash", "scripts/check/mutants.sh"], cwd=repo, env=env, capture_output=True, check=False, timeout=60
        )
        return run.returncode


class Mutants(unittest.TestCase):
    def test_a_run_with_only_timeouts_passes(self) -> None:
        self.assertEqual(checked(3, ""), 0)

    def test_a_survivor_beside_a_timeout_fails(self) -> None:
        self.assertEqual(checked(3, "src/lib.rs:1:1: replace f with ()\\n"), 2)

    def test_the_other_results_are_passed_on(self) -> None:
        for status in (0, 1, 2, 4):
            self.assertEqual(checked(status, ""), status)


if __name__ == "__main__":
    unittest.main()
