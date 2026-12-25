#!/usr/bin/env python3
# usage: scripts/adopt.py [--dry-run] [--data <dir>] <target> [path...] (copies the kit in, never over a change)
import hashlib
import re
import subprocess
import sys
from collections.abc import Iterable, Mapping
from dataclasses import dataclass, field
from pathlib import Path

SOURCE = Path(__file__).resolve().parent.parent
OWN = "quality/own.txt"
RECORD = "quality/adopted.txt"
VISIBILITY = "quality/visibility.txt"
TEMPLATE = "quality/templates/data/"
DATA_PARTS = ("AGENTS.md", "ASSURANCE.md", "CONTRIBUTING.md", "docs", ".claude")
NAME, DATA = b"__NAME__", b"__DATA__"
PLAIN = re.compile(r"[A-Za-z0-9._-]+")
SEEDS = {
    "CHANGELOG.md": ("scripts/changelog.py", "# Changelog\n\n## [Unreleased]\n"),
    "CLAUDE.md": ("AGENTS.md", "@AGENTS.md\n"),
}
FILE_MODES = {"100644": 0o644, "100755": 0o755}
COPY, DELETE, LEAVE = "copy", "delete", "leave"
ADDED = "added"
UPDATED = "updated from the kit"
REMOVED = "removed: gone from the kit"
KEPT = "kept: gone from the kit, but changed here"
MOVED = "moved to the data repo"
STRANDED = "changed here, and it belongs in the data repo now: move it there by hand"
KEPT_OUT = "left out: deleted here, and the kit changed it; name it to take it back"
YOURS = "left as is: differs from the kit and was never adopted; merge it by hand, or delete it and run again"
PORTED = "ported: changed here, and the kit changed it too"
STARTED = "started empty"
STARTED_REPO = "started the data repo"
APPROVERS = "next: list who approves deviations in .github/CODEOWNERS, then keep or drop each the kit brought"
DEVIATIONS = "quality/deviations.txt"
CODEOWNERS = ".github/CODEOWNERS"
USAGE = "usage: scripts/adopt.py [--dry-run] [--data <dir>] <target> [path...]"


@dataclass(frozen=True)
class Step:
    path: str
    act: str
    keep: str | None
    note: str


@dataclass(frozen=True)
class Record:
    commit: str
    version: str
    takes: tuple[str, ...]
    files: dict[str, str]


@dataclass(frozen=True)
class Blob:
    oid: str
    mode: int


def gone(path: str, was: str | None, now: str | None) -> Step:
    if now is None:
        return Step(path, LEAVE, None, "")
    if now == was:
        return Step(path, DELETE, None, REMOVED)
    return Step(path, LEAVE, None, KEPT)


def moved(path: str, was: str | None, now: str | None) -> Step:
    if now is None:
        return Step(path, LEAVE, None, "")
    if now == was:
        return Step(path, DELETE, None, MOVED)
    return Step(path, LEAVE, None, STRANDED)


def fresh(path: str, kit: str, now: str | None) -> Step:
    if now is None:
        return Step(path, COPY, kit, ADDED)
    if now == kit:
        return Step(path, LEAVE, kit, "")
    return Step(path, LEAVE, None, YOURS)


def adopted(path: str, kit: str, was: str, now: str | None, *, named: bool) -> Step:
    if now is None and named:
        return Step(path, COPY, kit, ADDED)
    if now is None:
        return Step(path, LEAVE, kit, "" if kit == was else KEPT_OUT)
    if now == was:
        return Step(path, LEAVE if kit == was else COPY, kit, "" if kit == was else UPDATED)
    return Step(path, LEAVE, kit, "" if kit in {was, now} else PORTED)


def plan(
    kit: Mapping[str, str],
    record: Mapping[str, str],
    here: Mapping[str, str],
    named: frozenset[str],
    away: frozenset[str] = frozenset(),
) -> list[Step]:
    steps: list[Step] = []
    for path in sorted(set(kit) | set(record)):
        upstream, was, now = kit.get(path), record.get(path), here.get(path)
        if upstream is None:
            steps.append(moved(path, was, now) if path in away else gone(path, was, now))
        elif was is None:
            steps.append(fresh(path, upstream, now))
        else:
            steps.append(adopted(path, upstream, was, now, named=path in named))
    return steps


def under(path: str, prefix: str) -> bool:
    folder = prefix.rstrip("/")
    return prefix == "." or path == folder or path.startswith(f"{folder}/")


def chosen[T](kit: Mapping[str, T], takes: Iterable[str]) -> dict[str, T]:
    return {path: value for path, value in kit.items() if any(under(path, prefix) for prefix in takes)}


def split[T](kit: Mapping[str, T]) -> tuple[dict[str, T], dict[str, T]]:
    data = chosen(kit, DATA_PARTS)
    return {path: value for path, value in kit.items() if path not in data}, data


def filled(template: Mapping[str, tuple[bytes, int]], name: str, data: str) -> dict[str, tuple[bytes, int]]:
    return {
        path: (text.replace(NAME, name.encode()).replace(DATA, data.encode()), mode)
        for path, (text, mode) in template.items()
    }


def data_dir(target: Path, given: str | None, visibility: str) -> Path | None:
    if given is not None:
        return Path(given)
    if visibility.strip() == "private":
        return None
    return target.parent / f"{target.name}-data"


def beside_problem(target: Path, data: Path) -> str | None:
    for name in (target.name, data.name):
        if not PLAIN.fullmatch(name):
            return f"{name} is not a plain repo name"
    if data.parent != target.parent:
        return f"{data} is not beside {target.name}: the data repo reaches it as ../{target.name}"
    return None


def seeds(wanted: Iterable[str]) -> dict[str, str]:
    present = set(wanted)
    return {path: text for path, (user, text) in SEEDS.items() if user in present}


def taken[T](kit: Mapping[str, T], takes: Iterable[str]) -> dict[str, T]:
    missing = [prefix for prefix in takes if not chosen(kit, [prefix])]
    if missing:
        message = f"{', '.join(missing)}: not in the kit"
        raise ValueError(message)
    return chosen(kit, takes)


def parse_record(text: str) -> Record:
    commit = version = ""
    takes: set[str] = set()
    files: dict[str, str] = {}
    for number, line in enumerate(text.splitlines(), 1):
        match line.split("\t"):
            case ["from", source, label]:
                commit, version = source, label
            case ["take", prefix]:
                takes.add(prefix)
            case ["file", digest, path]:
                files[path] = digest
            case _:
                message = f"{RECORD} line {number}: not from, take or file"
                raise ValueError(message)
    return Record(commit, version, tuple(sorted(takes)), files)


def record_text(record: Record) -> str:
    lines = [f"from\t{record.commit}\t{record.version}"]
    lines += [f"take\t{prefix}" for prefix in sorted(record.takes)]
    lines += [f"file\t{record.files[path]}\t{path}" for path in sorted(record.files)]
    return "\n".join(lines) + "\n"


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(SOURCE), *args], check=True, capture_output=True, text=True).stdout


def tree() -> dict[str, Blob]:
    blobs: dict[str, Blob] = {}
    for entry in filter(None, git("ls-tree", "-r", "-z", "--full-tree", "HEAD").split("\0")):
        meta, path = entry.split("\t", 1)
        mode, _, oid = meta.split()
        if mode in FILE_MODES:
            blobs[path] = Blob(oid, FILE_MODES[mode])
    own = set(git("show", f"HEAD:{OWN}").split()) if OWN in blobs else set[str]()
    return {path: blob for path, blob in blobs.items() if path not in own | {RECORD}}


def contents(oids: list[str]) -> dict[str, bytes]:
    wanted = list(dict.fromkeys(oids))
    batch = "".join(f"{oid}\n" for oid in wanted).encode()
    command = ["git", "-C", str(SOURCE), "cat-file", "--batch"]
    out = subprocess.run(command, input=batch, check=True, capture_output=True).stdout
    found: dict[str, bytes] = {}
    at = 0
    for oid in wanted:
        end = out.index(b"\n", at)
        size = int(out[at:end].split()[2])
        found[oid] = out[end + 1 : end + 1 + size]
        at = end + 2 + size
    return found


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def hashes(target: Path, paths: Iterable[str]) -> dict[str, str]:
    return {path: digest((target / path).read_bytes()) for path in paths if (target / path).is_file()}


@dataclass(frozen=True)
class Kit:
    commit: str
    version: str
    files: dict[str, tuple[bytes, int]]
    template: dict[str, tuple[bytes, int]]


def load_kit() -> Kit:
    blobs = tree()
    data = contents([blob.oid for blob in blobs.values()])
    files = {path: (data[blob.oid], blob.mode) for path, blob in blobs.items()}
    template = {path.removeprefix(TEMPLATE): file for path, file in files.items() if path.startswith(TEMPLATE)}
    kept = {path: file for path, file in files.items() if not path.startswith(TEMPLATE)}
    version = git("describe", "--tags", "--always", "--match", "v[0-9]*").strip()
    return Kit(git("rev-parse", "HEAD").strip(), version, kept, template)


@dataclass(frozen=True)
class Side:
    root: Path
    label: str
    files: dict[str, tuple[bytes, int]]
    seeds: dict[str, str]
    away: frozenset[str] = frozenset()
    extra: tuple[Step, ...] = field(default=())


def report(step: Step, was: str, now: str) -> str:
    line = f"{step.path}: {step.note}"
    return f"{line} (in the kit: git diff {was}..{now} -- {step.path})" if step.note == PORTED else line


def read_record(root: Path) -> Record:
    place = root / RECORD
    return parse_record(place.read_text() if place.exists() else "")


def carry_out(side: Side, steps: list[Step], started: Mapping[str, str]) -> None:
    for step in steps:
        place = side.root / step.path
        if step.act == COPY:
            data, mode = side.files[step.path]
            place.parent.mkdir(parents=True, exist_ok=True)
            place.write_bytes(data)
            place.chmod(mode)
        elif step.act == DELETE:
            place.unlink()
    for path, text in started.items():
        (side.root / path).write_text(text)


def sync(side: Side, kit: Kit, takes: tuple[str, ...], named: tuple[str, ...], *, dry_run: bool) -> list[str]:
    record = read_record(side.root)
    upstream = {path: digest(data) for path, (data, _) in side.files.items()}
    here = hashes(side.root, set(upstream) | set(record.files))
    steps = [*plan(upstream, record.files, here, frozenset(chosen(upstream, named)), side.away), *side.extra]
    lines = [side.label + report(step, record.commit, kit.commit) for step in steps if step.note]
    started = {path: text for path, text in side.seeds.items() if not (side.root / path).exists()}
    lines += [f"{side.label}{path}: {STARTED}" for path in started]
    if not dry_run:
        carry_out(side, steps, started)
        kept = {step.path: step.keep for step in steps if step.keep is not None}
        place = side.root / RECORD
        place.parent.mkdir(parents=True, exist_ok=True)
        place.write_text(record_text(Record(kit.commit, kit.version, takes, kept)))
    return lines


def start_data_repo(target: Path, data: Path, *, dry_run: bool) -> list[str]:
    if data.exists():
        if not (data / ".git").exists():
            message = f"{data} exists and is not a git repo"
            raise ValueError(message)
        return []
    if not dry_run:
        data.mkdir()
        subprocess.run(["git", "-C", str(data), "init", "-q"], check=True)
        terms = ["git", "-C", str(target), "config", "private.terms"]
        unset = subprocess.run(terms, check=False, capture_output=True).returncode != 0
        if (target / ".git").exists() and unset:
            subprocess.run([*terms, f"../{data.name}/private-terms.txt"], check=True)
    return [f"{data.name}: {STARTED_REPO}"]


def seeded_claude(target: Path) -> tuple[Step, ...]:
    place = target / "CLAUDE.md"
    seed = SEEDS["CLAUDE.md"][1]
    return (Step("CLAUDE.md", DELETE, None, MOVED),) if place.is_file() and place.read_text() == seed else ()


def sides(target: Path, data: Path | None, kit: Kit, takes: tuple[str, ...]) -> list[Side]:
    if data is None:
        wanted = chosen(kit.files, takes)
        return [Side(target, "", wanted, seeds(wanted))]
    code, docs = split(kit.files)
    wanted_code, wanted_docs = chosen(code, takes), chosen(docs, takes)
    if not wanted_docs and not (data / RECORD).exists():
        return [Side(target, "", wanted_code, seeds(wanted_code))]
    files = {**filled(kit.template, target.name, data.name), **wanted_docs}
    return [
        Side(target, "", wanted_code, seeds(wanted_code), frozenset(docs), seeded_claude(target)),
        Side(data, f"{data.name}/", files, {}),
    ]


def adopt(target: Path, named: tuple[str, ...], *, data: str | None = None, dry_run: bool) -> list[str]:
    target = target.resolve()
    if target == SOURCE:
        message = "the target is the kit itself"
        raise ValueError(message)
    kit = load_kit()
    taken(kit.files, named)
    visibility = (target / VISIBILITY).read_text() if (target / VISIBILITY).is_file() else ""
    place = data_dir(target, data, visibility)
    place = place if place is None else place.resolve()
    if place is not None and (problem := beside_problem(target, place)):
        raise ValueError(problem)
    records = [read_record(target)] + ([read_record(place)] if place is not None else [])
    takes = tuple(sorted({prefix for record in records for prefix in record.takes} | set(named))) or (".",)
    lines: list[str] = []
    into = f"{target}"
    for side in sides(target, place, kit, takes):
        if side.root != target:
            lines += start_data_repo(target, side.root, dry_run=dry_run)
            into += f", and its docs, rules and skills into {side.root}"
        lines += sync(side, kit, takes, named, dry_run=dry_run)
    if DEVIATIONS in chosen(kit.files, takes) and not (target / CODEOWNERS).exists():
        lines.append(APPROVERS)
    verb = "would take" if dry_run else "took"
    return [*lines, f"{verb} the kit at {kit.version} ({kit.commit}) into {into}"]


def main(argv: list[str]) -> None:
    args = list(argv)
    dry_run, data = False, None
    while args and args[0] in {"--dry-run", "--data"}:
        flag = args.pop(0)
        if flag == "--dry-run":
            dry_run = True
        elif args:
            data = args.pop(0)
    if not args or not Path(args[0]).is_dir():
        sys.exit(USAGE)
    try:
        lines = adopt(Path(args[0]), tuple(args[1:]), data=data, dry_run=dry_run)
    except ValueError as error:
        sys.exit(str(error))
    print("\n".join(lines))


if __name__ == "__main__":
    main(sys.argv[1:])
