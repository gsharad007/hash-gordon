#!/usr/bin/env python3
# usage: scripts/protect.py [--dry-run | --check] [repo-dir] (applies quality/ruleset.json with your gh login)
import json
import re
import subprocess
import sys
from collections.abc import Callable, Sequence
from functools import partial
from pathlib import Path
from typing import Any

TIMEOUT = 120
RULESET = "quality/ruleset.json"
RULESETS = "repos/{owner}/{repo}/rulesets"
PLAN = "a private repo needs GitHub Pro or Team for rulesets: upgrade, or leave it unprotected"
USAGE = "usage: scripts/protect.py [--dry-run | --check] [repo-dir]"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")

Gh = Callable[[Sequence[str], str], subprocess.CompletedProcess[str]]


def gh_in(folder: Path, args: Sequence[str], stdin: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["gh", "api", *args], cwd=folder, input=stdin, check=False, capture_output=True, text=True, timeout=TIMEOUT
    )


def load(folder: Path) -> dict[str, Any]:
    place = folder / RULESET
    if not place.is_file():
        message = f"{folder} has no {RULESET}"
        raise ValueError(message)
    return json.loads(place.read_text())


def payload(folder: Path) -> str:
    return json.dumps(load(folder), indent=2)


def jobs(folder: Path) -> set[str]:
    names: set[str] = set()
    for workflow in sorted((folder / ".github/workflows").glob("*.yml")):
        inside = False
        for line in workflow.read_text().splitlines():
            if line and not line.startswith((" ", "#")):
                inside = line.rstrip() == "jobs:"
            elif inside and (found := JOB.match(line)):
                names.add(found[1])
    return names


def missing(folder: Path) -> list[str]:
    known = jobs(folder)
    absent: list[str] = []
    for rule in load(folder)["rules"]:
        if rule["type"] != "required_status_checks":
            continue
        checks = rule.get("parameters", {}).get("required_status_checks", [])
        if not checks:
            message = f"{RULESET} requires status checks and names no check: name one, or drop the rule"
            raise ValueError(message)
        absent += [check["context"] for check in checks if check["context"] not in known]
    return absent


def answered(done: subprocess.CompletedProcess[str]) -> str:
    if done.returncode == 0:
        return done.stdout
    message = done.stderr.strip()
    raise ValueError(f"{message}\n{PLAN}" if "Upgrade to GitHub Pro" in message else message)


def apply(folder: Path, gh: Gh) -> str:
    body = payload(folder)
    name = json.loads(body)["name"]
    listed = json.loads(answered(gh((f"{RULESETS}?includes_parents=false&per_page=100",), "")))
    found = [ruleset["id"] for ruleset in listed if ruleset["name"] == name]
    method, path, verb = ("PUT", f"{RULESETS}/{found[0]}", "updated") if found else ("POST", RULESETS, "created")
    answered(gh(("--method", method, path, "--input", "-"), body))
    return f"{verb} the ruleset {name}"


def main(argv: list[str]) -> None:
    args = list(argv)
    flag = args.pop(0) if args and args[0] in {"--dry-run", "--check"} else ""
    if len(args) > 1 or (args and not Path(args[0]).is_dir()):
        sys.exit(USAGE)
    folder = Path(args[0] if args else ".").resolve()
    try:
        if flag == "--check":
            if absent := missing(folder):
                sys.exit("\n".join(f"{RULESET} requires {name}, a job no workflow has" for name in absent))
        elif flag == "--dry-run":
            print(payload(folder))
        else:
            print(apply(folder, partial(gh_in, folder)))
    except ValueError as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main(sys.argv[1:])
