#!/usr/bin/env python3
# usage: scripts/comments.py list [path...] | apply plan | drop-docs [path...] | lean outdir
import pathlib
import re
import subprocess
import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass

TIMEOUT = 120

SLASH = (".rs", ".slint", ".c", ".cc", ".cpp", ".cxx", ".h", ".hh", ".hpp", ".cs")
HASH = (".sh", ".py", ".ps1", ".toml", ".yml", ".yaml", ".feature", "Dockerfile")
DASH = (".lean",)
SKIP = ("vendor/", "spikes/", "supply-chain/")
USAGE_LINES = 3
ALLOWED = re.compile(r"^(HACK|WORKAROUND|WHY): \S")
SOURCE = re.compile(r"https://\S+")
DIRECTIVE = re.compile(r"^(shellcheck (source|shell)=|syntax=)")
WAIVER = re.compile(r"\b(noqa|type: *ignore|pyright: *ignore|NOLINT|shellcheck disable|eslint-disable)")
PINNED = re.compile(r"\buses: [^@\s]+@(?:[0-9a-f]{40}|[0-9a-f]{64}) # v\d+(\.\d+)*$")
DOCSTRING = re.compile(r'^\s*[rRbBuUfF]?("""|\'\'\')')
DEFINITION = re.compile(r"\s*(async def|def|class) .*:\s*$")
DOC_LINE = re.compile(r"^\s*//[/!]")
DOC_PREFIX = re.compile(r"^\s*//[/!] ?")
FENCE = re.compile(r"^\s*```\s*([\w, -]*?)\s*$")
RUST_TESTED = frozenset(
    {"rust", "should_panic", "no_run", "compile_fail", "test_harness", "edition2015", "edition2018", "edition2021"}
    | {"edition2024"}
)
INNER = {"rust": "doctest.rs", "lean": "proof.lean"}
PROSE = "doc comment prose: attach docs with #[doc = include_str!(...)]; a doc comment holds only examples a tool runs"
UNTESTED = "doc comment example no tool runs: use a doctest rustdoc runs or a Lean proof the Lean check compiles"
UNCLOSED = "doc comment example never closed: end it with ```"
DOCSTRING_PROSE = "docstring: delete it, or keep only doctest examples the Python check runs"


@dataclass(frozen=True)
class Syntax:
    line: re.Pattern[str]
    block: re.Pattern[str] | None
    marker: str
    quotes: str


SYNTAX = {
    SLASH: Syntax(re.compile(r"(?<![:/])//"), re.compile(r"(?<![:/])/\*"), "//", '"'),
    HASH: Syntax(re.compile(r"(^|\s)#(?!!)"), re.compile(r"^\s*<#"), "#", "\"'"),
    DASH: Syntax(re.compile(r"(^|\s)--(\s|$)"), re.compile(r"(^|\s)/-"), "--", '"'),
}


def syntax_of(name: str) -> Syntax | None:
    return next((syntax for suffixes, syntax in SYNTAX.items() if name.endswith(suffixes)), None)


def outside_string(quotes: str, line: str, at: int) -> bool:
    return all(line[:at].count(quote) % 2 == 0 for quote in quotes)


def first_match(syntax: Syntax, pattern: re.Pattern[str], line: str) -> int | None:
    matches = (match for match in pattern.finditer(line) if outside_string(syntax.quotes, line, match.start()))
    found = next(matches, None)
    return None if found is None else found.start() + len(found.group(0)) - len(found.group(0).lstrip())


def comment_text(syntax: Syntax, line: str) -> str | None:
    at = first_match(syntax, syntax.line, line)
    return None if at is None else line[at + len(syntax.marker) :].strip()


def is_directive(number: int, line: str, text: str) -> bool:
    usage = number <= USAGE_LINES and text.startswith("usage: ")
    requires = number == 1 and line.startswith("#Requires -")
    return usage or requires or DIRECTIVE.match(text) is not None or PINNED.search(line) is not None


def fence_language(name: str, info: str) -> str | None:
    tokens = {token for token in re.split(r"[,\s]+", info) if token}
    if tokens == {"lean"}:
        return "lean"
    return "rust" if name.endswith(".rs") and tokens <= RUST_TESTED else None


@dataclass(frozen=True)
class Fence:
    line: int
    language: str | None
    code: list[str]
    closed: bool


@dataclass(frozen=True)
class DocBlock:
    start: int
    end: int
    fences: list[Fence]
    prose: list[int]


def doc_runs(lines: list[str]) -> Iterator[tuple[int, int]]:
    index = 0
    while index < len(lines):
        if DOC_LINE.match(lines[index]):
            end = index
            while end < len(lines) and DOC_LINE.match(lines[end]):
                end += 1
            yield index, end
            index = end
        else:
            index += 1


def read_block(name: str, lines: list[str], start: int, end: int) -> DocBlock:
    fences: list[Fence] = []
    prose: list[int] = []
    current: Fence | None = None
    for index in range(start, end):
        body = DOC_PREFIX.sub("", lines[index], count=1)
        fence = FENCE.match(body)
        if current is not None and fence and not fence.group(1):
            fences.append(Fence(current.line, current.language, current.code, closed=True))
            current = None
        elif current is not None:
            current.code.append(body)
        elif fence:
            current = Fence(index, fence_language(name, fence.group(1)), [], closed=False)
        elif body.strip():
            prose.append(index)
    if current is not None:
        fences.append(current)
    return DocBlock(start, end, fences, prose)


def doc_blocks(name: str, lines: list[str]) -> list[DocBlock]:
    return [read_block(name, lines, start, end) for start, end in doc_runs(lines)] if name.endswith(SLASH) else []


def fence_findings(fence: Fence) -> Iterator[tuple[int, str]]:
    if not fence.closed:
        yield fence.line + 1, UNCLOSED
    if fence.language is None:
        yield fence.line + 1, UNTESTED
        return
    for offset, code in enumerate(fence.code, 1):
        for reason in line_findings(INNER[fence.language], [code], 0, inner=True):
            yield fence.line + 1 + offset, reason


def block_findings(block: DocBlock) -> list[tuple[int, str]]:
    found = [(index + 1, PROSE) for index in block.prose]
    return found + [finding for fence in block.fences for finding in fence_findings(fence)]


def lean_blocks(name: str, text: str) -> list[tuple[int, str]]:
    fences = [fence for block in doc_blocks(name, text.splitlines()) for fence in block.fences]
    return [
        (fence.line + 1, "".join(f"{code}\n" for code in fence.code)) for fence in fences if fence.language == "lean"
    ]


def verdict(syntax: Syntax, number: int, line: str, text: str) -> str | None:
    if WAIVER.search(text):
        return "inline lint waiver: record the exception in the tool's config"
    if syntax.marker == "//" and text.startswith(("/", "!")):
        return "doc comment: attach docs with #[doc = include_str!(...)]"
    if is_directive(number, line, text) or ALLOWED.match(text) or SOURCE.search(text):
        return None
    return "comment: delete it, or keep one HACK:, WORKAROUND:, WHY: or source-link line"


def is_docstring(lines: list[str], index: int) -> bool:
    if not DOCSTRING.match(lines[index]):
        return False
    code = [line for line in lines[:index] if line.strip() and not line.lstrip().startswith("#")]
    return not code or DEFINITION.match(code[-1]) is not None


def docstring_body(lines: list[str], index: int) -> list[str]:
    opening = DOCSTRING.match(lines[index])
    quote = "" if opening is None else opening.group(1)
    first = lines[index][opening.end() if opening else 0 :]
    if quote in first:
        return [first.split(quote, 1)[0]]
    body = [first]
    for line in lines[index + 1 :]:
        if quote in line:
            return [*body, line.split(quote, 1)[0]]
        body.append(line)
    return body


def is_doctest_only(body: list[str]) -> bool:
    state = "start"
    examples = 0
    for raw in body:
        line = raw.strip()
        if not line:
            state = "start"
        elif line.startswith(">>>"):
            state, examples = "example", examples + 1
        elif state == "start":
            return False
        elif not (line.startswith("...") and state == "example"):
            state = "output"
    return examples > 0


def line_findings(name: str, lines: list[str], index: int, *, inner: bool = False) -> Iterator[str]:
    syntax = syntax_of(name)
    line = lines[index]
    if syntax is None:
        return
    if syntax.block is not None and first_match(syntax, syntax.block, line) is not None:
        yield "block comment: use one line"
    if name.endswith(".py") and is_docstring(lines, index) and not is_doctest_only(docstring_body(lines, index)):
        yield DOCSTRING_PROSE
    text = comment_text(syntax, line)
    reason = None if text is None else verdict(syntax, USAGE_LINES + 1 if inner else index + 1, line, text)
    if reason is not None:
        yield reason


def is_comment_only(name: str, number: int, line: str) -> bool:
    syntax = syntax_of(name)
    if (
        syntax is None
        or not line.lstrip().startswith(syntax.marker)
        or (syntax.marker == "//" and DOC_LINE.match(line))
    ):
        return False
    text = comment_text(syntax, line)
    return text is not None and not is_directive(number, line, text)


def run_starts(name: str, lines: list[str]) -> Iterator[int]:
    for index in range(1, len(lines)):
        pair = is_comment_only(name, index, lines[index - 1]) and is_comment_only(name, index + 1, lines[index])
        starts = index == 1 or not is_comment_only(name, index - 1, lines[index - 2])
        if pair and starts:
            yield index


def findings(name: str, text: str) -> list[tuple[int, str]]:
    lines = text.splitlines()
    blocks = doc_blocks(name, lines)
    in_blocks = {index for block in blocks for index in range(block.start, block.end)}
    found = [
        (index + 1, reason)
        for index in range(len(lines))
        if index not in in_blocks
        for reason in line_findings(name, lines, index)
    ]
    found += [finding for block in blocks for finding in block_findings(block)]
    found += [(start, "comment over one line: keep one line") for start in run_starts(name, lines)]
    return sorted(set(found))


def rewrite(name: str, line: str, action: str) -> str | None:
    syntax = syntax_of(name)
    at = None if syntax is None else first_match(syntax, syntax.line, line)
    if syntax is None or at is None:
        sys.exit(f"{name}: no comment in {line}")
    code, text = line[:at].rstrip(), line[at + len(syntax.marker) :].strip()
    if action == "delete":
        return code or None
    return f"{line[:at]}{syntax.marker} {action}: {text}"


def drop_docs(text: str) -> str:
    lines = text.splitlines(keepends=True)
    prose = {index for block in doc_blocks("a.rs", lines) for index in block.prose}
    return "".join(line for index, line in enumerate(lines) if index not in prose)


def is_checked(name: str) -> bool:
    return syntax_of(name) is not None and not name.startswith(SKIP)


def tracked(paths: list[str]) -> list[pathlib.Path]:
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", *paths]
    listed = subprocess.run(command, capture_output=True, text=True, check=True, timeout=TIMEOUT).stdout.split("\0")
    return [pathlib.Path(name) for name in dict.fromkeys(listed) if is_checked(name) and pathlib.Path(name).is_file()]


def show(paths: list[str]) -> None:
    for path in tracked(paths):
        for number, reason in findings(str(path), path.read_text()):
            print(f"{path}:{number}: {reason}")


def apply(paths: list[str]) -> None:
    plan: dict[str, dict[int, str]] = {}
    for entry in pathlib.Path(paths[0]).read_text().split("\n"):
        if entry.strip():
            place, action = entry.split()
            name, number = place.rsplit(":", 1)
            plan.setdefault(name, {})[int(number)] = action
    for name, actions in plan.items():
        lines = pathlib.Path(name).read_text().split("\n")
        for number in sorted(actions, reverse=True):
            changed = rewrite(name, lines[number - 1], actions[number])
            lines[number - 1 : number] = [] if changed is None else [changed]
        pathlib.Path(name).write_text("\n".join(lines))


def drop(paths: list[str]) -> None:
    for path in tracked(paths or ["*.rs"]):
        path.write_text(drop_docs(path.read_text()))


def write_lean(paths: list[str]) -> None:
    out = pathlib.Path(paths[0])
    out.mkdir(parents=True, exist_ok=True)
    for path in tracked([]):
        for line, code in lean_blocks(str(path), path.read_text()):
            place = out / f"{str(path).replace('/', '_')}-L{line}.lean"
            place.write_text(code)
            print(place)


COMMANDS: dict[str, Callable[[list[str]], None]] = {"list": show, "apply": apply, "drop-docs": drop, "lean": write_lean}


def main(argv: list[str]) -> None:
    command = argv[1] if len(argv) > 1 else ""
    if command not in COMMANDS or (command in {"apply", "lean"} and len(argv[2:]) != 1):
        sys.exit("usage: scripts/comments.py list [path...] | apply plan | drop-docs [path...] | lean outdir")
    COMMANDS[command](argv[2:])


if __name__ == "__main__":
    main(sys.argv)
