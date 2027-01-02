#!/usr/bin/env python3
# usage: scripts/private.py [terms-file] (lists what a public repo must not hold, in its files and history)
import hashlib
import re
import subprocess
import sys
from collections.abc import Iterable, Iterator
from dataclasses import dataclass
from pathlib import Path

TIMEOUT = 3600

HOME = "home directory"
NETWORK = "private network address"
HOST = "internal host name"
EMAIL = "email address"
TERM = "private term"
ADVICE = (
    "a public repo holds none of the above (docs/public-private.md): move it to the data repo beside it "
    "and rewrite the history that holds it; "
    "a repo that keeps private data says private in quality/visibility.txt"
)
RULEBOOKS = frozenset({"quality/planted.txt", "scripts/private.py", "scripts/test_private.py"})
# WHY: cargo vet copies in the audits of others, signed by the addresses they publish them under
CITED = frozenset({"supply-chain/imports.lock"})
GENERIC_HOMES = "runner|user|username|example|you|name|me|linuxbrew|Shared|vscode|codespace|ubuntu"
OCTET = r"(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)"
KNOWN_HOSTS = frozenset({"host.docker.internal", "metadata.google.internal"})
FORGES = frozenset({"github.com", "gitlab.com", "bitbucket.org", "codeberg.org", "ssh.dev.azure.com"})
PATTERNS = (
    (
        HOME,
        re.compile(
            rf"(?<![\w.~-])(?:/mnt/[a-z])?(?:/home/|/Users/|[A-Za-z]:[\\/]{{1,2}}Users[\\/]{{1,2}})"
            rf"(?!(?:{GENERIC_HOMES})(?![\w.-]))[A-Za-z0-9]"
        ),
    ),
    (
        NETWORK,
        re.compile(
            rf"(?<![\w.])(?:10(?:\.{OCTET}){{3}}|192\.168(?:\.{OCTET}){{2}}"
            rf"|172\.(?:1[6-9]|2\d|3[01])(?:\.{OCTET}){{2}}|169\.254(?:\.{OCTET}){{2}})(?!\.?\d)"
        ),
    ),
)
HOST_NAME = re.compile(
    r"(?:://|@)((?:[A-Za-z0-9-]+\.)*[A-Za-z0-9-]+\.(?:lan|local|internal|intranet|corp|localdomain|home\.arpa))"
    r"(?![\w-]|\.\w)",
    re.IGNORECASE,
)
ADDRESS = re.compile(r"(?<![\w.%+-])[\w.%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}(?![\w-])")
ALLOWED_DOMAIN = re.compile(
    r"(?:.+\.)?(?:example|invalid|test|localhost|example\.(?:com|org|net))|users\.noreply\.github\.com",
    re.IGNORECASE,
)
SAMPLE = r"(?:example|sample|template)"
SERVICE_ADDRESSES = frozenset({"noreply@github.com", "support@github.com"})
LOCAL_ONLY = re.compile(
    rf"(?:^|/)(?:[^/]*\.local(?:\.[^/]*)?|\.envrc|\.env(?:\.(?!{SAMPLE}$)[^/]+)?|(?![^/]*{SAMPLE}\.env$)[^/]+\.env)$"
    r"|(?:^|/)\.claude/(?:[^/]*memory[^/]*|projects|todos)/"
)
PUBLISHED = ("HEAD", "--branches", "--tags", "--remotes=origin")
LOG_OPTIONS = ("--no-color", "--no-ext-diff", "--no-renames", "--diff-merges=remerge")
FIELD = "\x1f"
RECORD = "\x1e"
COMMIT_FIELDS = 4


@dataclass(frozen=True)
class Commit:
    sha: str
    author: str
    committer: str
    message: str


def allowed_email(address: str) -> bool:
    local, _, domain = address.rpartition("@")
    if not local:
        return False
    if local == "git":
        return domain.lower() in FORGES or bool(ALLOWED_DOMAIN.fullmatch(domain))
    return bool(ALLOWED_DOMAIN.fullmatch(domain)) or address.lower() in SERVICE_ADDRESSES


def line_kinds(line: str) -> list[str]:
    kinds = [kind for kind, pattern in PATTERNS if pattern.search(line)]
    if any(host.lower() not in KNOWN_HOSTS for host in HOST_NAME.findall(line)):
        kinds.append(HOST)
    if any(not allowed_email(address) for address in ADDRESS.findall(line)):
        kinds.append(EMAIL)
    return kinds


def local_only(path: str) -> bool:
    return bool(LOCAL_ONLY.search(path))


def read_terms(text: str) -> list[str]:
    return [term.strip().lower() for term in text.splitlines() if term.strip()]


def findings(where: str, line: str, terms: list[str], *, patterns: bool = True) -> list[str]:
    text = line.strip()[:160]
    kinds = line_kinds(line) if patterns else []
    if any(term in line.lower() for term in terms):
        kinds.append(TERM)
    return [f"{where}: {kind}: {text}" for kind in kinds]


def cited(path: str, found: list[str]) -> list[str]:
    return [one for one in found if path not in CITED or f": {EMAIL}: " not in one]


def header_path(line: str) -> str:
    sides = line.removeprefix("diff --git ")
    return sides[(len(sides) - 1) // 2 + 1 :].removeprefix("b/")


def added(log: Iterable[str]) -> Iterator[tuple[str, str, str]]:
    sha = path = ""
    header = False
    for raw in log:
        line = raw.rstrip("\n")
        if line.startswith("commit "):
            sha, header = line.removeprefix("commit "), False
        elif line.startswith("diff --git "):
            path, header = header_path(line), True
        elif line.startswith("@@"):
            header = False
        elif line.startswith("+") and not header:
            yield sha, path, line[1:]


def written(log: Iterable[str]) -> list[tuple[str, str]]:
    kept: dict[tuple[str, str], bool] = {}
    sha = path = ""
    for raw in log:
        line = raw.rstrip("\n")
        if line.startswith("commit "):
            sha = line.removeprefix("commit ")
        elif line.startswith("diff --git "):
            path = header_path(line)
            kept[sha, path] = True
        elif line.startswith("deleted file mode "):
            kept[sha, path] = False
    return [key for key, still in kept.items() if still]


def commits(text: str) -> list[Commit]:
    found: list[Commit] = []
    for record in text.split(RECORD):
        fields = record.lstrip("\n").split(FIELD)
        if len(fields) == COMMIT_FIELDS:
            found.append(Commit(*fields))
    return found


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, capture_output=True, text=True, errors="replace", timeout=TIMEOUT
    ).stdout


def tree_findings(terms: list[str]) -> list[str]:
    found: list[str] = []
    for name in git("ls-files", "-z", "--cached", "--others", "--exclude-standard").split("\0"):
        path = Path(name)
        if not name or not path.is_file():
            continue
        if local_only(name):
            found.append(f"{name}: local-only file")
        data = path.read_bytes()
        if b"\0" in data:
            continue
        for n, line in enumerate(data.decode(errors="replace").splitlines(), 1):
            found += cited(name, findings(f"{name}:{n}", line, terms, patterns=name not in RULEBOOKS))
    return found


def cache_key(rules: bytes, terms: list[str]) -> str:
    return hashlib.sha256(rules + b"\0" + "\n".join(terms).encode()).hexdigest()


def checked(cached: str, key: str) -> list[str]:
    fields = cached.split()
    return fields[1:] if fields[:1] == [key] else []


def succeeds(*args: str) -> bool:
    return subprocess.run(["git", *args], check=False, capture_output=True, timeout=TIMEOUT).returncode == 0


def history_findings(terms: list[str], revisions: list[str]) -> list[str]:
    found: list[str] = []
    log = git("log", "-p", *LOG_OPTIONS, "--format=commit %H", *revisions, "--").splitlines()
    found += [f"commit {sha[:12]} added to {path}: local-only file" for sha, path in written(log) if local_only(path)]
    for sha, path, line in added(log):
        where = f"commit {sha[:12]} added to {path}"
        found += cited(path, findings(where, line, terms, patterns=path not in RULEBOOKS))
    shape = FIELD.join(["%H", "%an", "%cn", "%B"]) + RECORD
    for commit in commits(git("log", f"--format={shape}", *revisions, "--")):
        where = f"commit {commit.sha[:12]}"
        found += findings(f"{where} people", f"{commit.author} {commit.committer}", terms, patterns=False)
        for line in commit.message.splitlines():
            found += findings(f"{where} message", line, terms)
    return found


def checked_history(terms: list[str]) -> list[str]:
    if not succeeds("rev-parse", "--verify", "--quiet", "HEAD"):
        return []
    record = Path(git("rev-parse", "--git-path", "private-checked").strip())
    key = cache_key(Path(__file__).read_bytes(), terms)
    tips = git("log", "--no-walk", "--format=%H", *PUBLISHED, "--").split()
    cached = checked(record.read_text() if record.is_file() else "", key)
    seen = [sha for sha in cached if succeeds("cat-file", "-e", f"{sha}^{{commit}}")]
    found = history_findings(terms, [*tips, "--not", *seen] if seen else tips)
    if not found:
        record.write_text(" ".join([key, *tips]) + "\n")
    return found


def main(argv: list[str]) -> int:
    terms = read_terms(Path(argv[1]).read_text()) if len(argv) > 1 else []
    found = list(dict.fromkeys([*tree_findings(terms), *checked_history(terms)]))
    for line in found:
        print(line)
    if found:
        print(ADVICE)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
