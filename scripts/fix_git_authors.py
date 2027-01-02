#!/usr/bin/env python3
# usage: scripts/fix_git_authors.py [--config <json>] [--apply] (maps the authors and committers its config names)
import argparse
import json
import os
import re
import subprocess
from collections import Counter
from datetime import UTC, datetime
from pathlib import Path
from typing import NamedTuple, NoReturn

TIMEOUT = 3600

ROOT = Path.cwd()
CONFIG = Path(__file__).with_suffix(".local.json")

PAIR_SIZE = 2
IDENTITY = re.compile(r"[^<>\n]+ <[^<>\n]*>")
Refs = dict[str, str]


def fail(message: str) -> NoReturn:
    raise SystemExit(message)


class Record(NamedTuple):
    tree: bytes
    parents: tuple[str, ...]
    identity: bytes
    message: bytes
    replaced: bool


def git(*args: str, data: bytes | None = None) -> bytes:
    return subprocess.run(
        ["git", *args],
        cwd=ROOT,
        input=data,
        stdout=subprocess.PIPE,
        env=dict(os.environ, GIT_NO_REPLACE_OBJECTS="1"),
        check=True,
        timeout=TIMEOUT,
    ).stdout


def remote() -> Refs:
    return {
        ref: oid
        for oid, ref in (
            line.split() for line in git("ls-remote", "--refs", "--heads", "--tags", "origin").decode().splitlines()
        )
    }


def refs() -> Refs:
    rows = (
        git(
            "for-each-ref",
            "--format=%(refname) %(objectname) %(objecttype) %(symref)",
            "refs/heads",
            "refs/remotes/origin",
            "refs/tags",
        )
        .decode()
        .splitlines()
    )
    local: Refs = {}
    for row in rows:
        ref, oid, kind, sym = row.split(" ", 3)
        if sym:
            continue
        if kind != "commit":
            fail(f"Unsupported {kind}: {ref}. Inspect manually.")
        local[ref] = oid
    return local


def tracking(ref: str) -> str:
    return ref.replace("refs/heads/", "refs/remotes/origin/", 1)


def duplicate(record: Record, records: dict[str, Record]) -> str | None:
    if record.replaced or len(record.parents) != PAIR_SIZE:
        return None
    a, b = record.parents
    left, right = records[a], records[b]
    if left.replaced == right.replaced or not left.parents or left.tree != record.tree:
        return None
    if left._replace(replaced=False) != right._replace(replaced=False):
        return None
    return b if left.replaced else a


def person(fields: list[bytes], role: bytes, mapping: dict[bytes, bytes]) -> tuple[bytes, bytes, bytes]:
    line = next(x for x in fields if x.startswith(role + b" "))
    identity, date, zone = line[len(role) + 1 :].rsplit(b" ", 2)
    return identity, line, b" ".join([role, mapping.get(identity, identity), date, zone])


def rewrite(fields: list[bytes], msg: bytes, mapped: Refs, people: dict[bytes, bytes], *, apply: bool) -> str:
    out: list[bytes] = []
    for field in fields:
        if field.startswith((b"gpgsig ", b"gpgsig-sha256 ")):
            continue
        if field.startswith(b"parent "):
            out.append(b"parent " + mapped[field[7:].decode()].encode())
        else:
            out.append(people.get(field, field))
    content = b"\n".join(out) + b"\n\n" + msg
    flags = ["-w"] if apply else []
    new = git("hash-object", *flags, "-t", "commit", "--stdin", data=content).decode().strip()
    if apply and git("cat-file", "commit", new) != content:
        fail(f"Object mismatch for {new}")
    return new


def plan(local: Refs, mapping: dict[bytes, bytes], known: set[bytes], *, apply: bool) -> Refs:
    ids = (
        git("rev-list", "--topo-order", "--reverse", "--stdin", data="\n".join(set(local.values())).encode())
        .decode()
        .splitlines()
    )
    mapped: Refs = {}
    records: dict[str, Record] = {}
    authors = Counter[bytes]()
    signed = 0
    for oid in ids:
        raw = git("cat-file", "commit", oid)
        header, msg = raw.split(b"\n\n", 1)
        fields = re.split(rb"\n(?! )", header)
        tree = fields[0]
        parents = [x[7:].decode() for x in fields if x.startswith(b"parent ")]
        identity, author, new_author = person(fields, b"author", mapping)
        committer_identity, committer, new_committer = person(fields, b"committer", mapping)
        authors.update({identity, committer_identity})
        new_parents = [mapped[p] for p in parents]

        record = Record(tree, tuple(parents), mapping.get(identity, identity), msg, identity in mapping)
        records[oid] = record
        keep = duplicate(record, records)
        if not keep and new_author == author and new_committer == committer and parents == new_parents:
            mapped[oid] = oid
            continue
        if any(x.startswith(b"mergetag ") for x in fields):
            fail(f"Inspect embedded tag in {oid}")
        signed += any(x.startswith((b"gpgsig ", b"gpgsig-sha256 ")) for x in fields)
        if keep:
            print("Duplicate merge", oid, "->", keep)
            mapped[oid] = mapped[keep]
        else:
            mapped[oid] = rewrite(fields, msg, mapped, {author: new_author, committer: new_committer}, apply=apply)
    for name, count in authors.items():
        if name not in known:
            print(count, name.decode(errors="replace"), "->", mapping.get(name, b"unmapped, unchanged").decode())
    print(sum(k != v for k, v in mapped.items()), "changed commits,", signed, "signatures removed")
    return {r: mapped[h] for r, h in local.items()}


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Preview Git author changes from the target checkout.", allow_abbrev=False
    )
    parser.add_argument("--config", type=Path, default=CONFIG, help="JSON settings (default: %(default)s)")
    parser.add_argument(
        "--apply", action="store_true", help="Back up and rewrite matching local and origin branches and tags"
    )
    args = parser.parse_args()
    if not args.config.is_file():
        fail(f"Missing {args.config}. Supply origin, map and keep in JSON.")
    settings = json.loads(args.config.read_text(encoding="utf-8-sig"))
    for entry in [*settings["map"], *settings["map"].values(), *settings["keep"]]:
        if not IDENTITY.fullmatch(entry):
            fail(f"{args.config}: {entry} is not Name <email>")
    mapping = {old.encode(): new.encode() for old, new in settings["map"].items()}
    known = set(mapping.values()) | {name.encode() for name in settings["keep"]}
    for flags in [[], ["--push"]]:
        if git("remote", "get-url", *flags, "--all", "origin").decode().splitlines() != [settings["origin"]]:
            fail("Unexpected origin URL")
    if git("rev-parse", "--is-shallow-repository").strip() != b"false":
        fail("Full history required")
    local, published = refs(), remote()
    if any(local.get(tracking(r)) != h for r, h in published.items()):
        fail("Origin changed. Fetch and review before retrying.")
    after = plan(local, mapping, known, apply=args.apply)
    changes = {r: h for r, h in local.items() if after[r] != h}
    updates = {r: after[tracking(r)] for r in published if tracking(r) in changes}
    for r, h in updates.items():
        print(r, published[r][:10], "->", h[:10])
    print(len(changes), "local refs,", len(updates), "published refs")
    if not args.apply or not changes:
        return

    publish(local, published, after, changes, updates)


def publish(local: Refs, published: Refs, after: Refs, changes: Refs, updates: Refs) -> None:
    backup = Path(git("rev-parse", "--absolute-git-dir").decode().strip()) / (
        "before-authors-" + datetime.now(UTC).strftime("%Y%m%d-%H%M%S-%f") + ".bundle"
    )
    git("bundle", "create", str(backup), "--all")
    git("bundle", "verify", str(backup))
    print("Recovery bundle", backup, flush=True)
    for r, old in changes.items():
        git("diff", "--quiet", old, after[r], "--")
    if refs() != local or remote() != published:
        fail("Refs changed during preparation")
    if updates:
        git(
            "push",
            "--atomic",
            "--no-follow-tags",
            *[f"--force-with-lease={r}:{published[r]}" for r in updates],
            "origin",
            *[f"{h}:{r}" for r, h in updates.items()],
        )
    # WHY: Push may already have advanced remote-tracking refs.
    current = refs()
    commands = [f"update {r} {after[r]} {old}\n" for r, old in changes.items() if current.get(r) != after[r]]
    if commands:
        git("update-ref", "-m", "Map Git authors", "--stdin", data="".join(commands).encode())
    if refs() != after or remote() != (published | updates):
        fail("Refs differ after rewrite. Inspect before retrying.")
    print("Local and published refs match the plan.")


if __name__ == "__main__":
    main()
