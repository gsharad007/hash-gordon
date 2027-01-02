#!/usr/bin/env python3
# usage: scripts/code_only.py (lists the doc and agent files a public code repo should not hold; fails on any)
import posixpath
import re
import subprocess
import sys
from collections.abc import Iterable
from pathlib import Path

TIMEOUT = 120

AGENT_DIRS = frozenset({".claude", ".cursor", ".gemini", ".windsurf"})
AGENT_FILES = frozenset({".cursorrules", ".windsurfrules"})
DOC_SUFFIXES = (".md", ".mdx", ".mdc", ".markdown", ".rst", ".adoc")
ROOT_DOCS = frozenset({"README.md", "SECURITY.md", "CHANGELOG.md"})
ROOT_LEGAL = ("LICENSE", "COPYING")
GITHUB_TEMPLATES = re.compile(
    r"\.github/(?:(?:PULL_REQUEST_TEMPLATE|pull_request_template)(?:\.md|/.+)|ISSUE_TEMPLATE/.+)"
)
TEST_DIRS = frozenset({"tests", "testdata", "test-data", "fixtures"})
INCLUDE = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')
WHY = "a doc or agent file: keep it in the data repo beside this one"


def doc_or_agent(path: str) -> bool:
    *folders, name = path.split("/")
    in_docs = bool(folders) and folders[0] == "docs"
    return in_docs or bool(AGENT_DIRS & set(folders)) or name in AGENT_FILES or name.lower().endswith(DOC_SUFFIXES)


def kept(path: str, included: frozenset[str], packages: frozenset[str]) -> bool:
    *folders, name = path.split("/")
    at_root = not folders and (name in ROOT_DOCS or name.startswith(ROOT_LEGAL))
    package_readme = name == "README.md" and posixpath.dirname(path) in packages
    test_data = bool(TEST_DIRS & set(folders))
    return at_root or package_readme or test_data or path in included or bool(GITHUB_TEMPLATES.fullmatch(path))


def strays(paths: Iterable[str], included: frozenset[str], packages: frozenset[str]) -> list[str]:
    return [path for path in paths if doc_or_agent(path) and not kept(path, included, packages)]


def includes(path: str, text: str) -> set[str]:
    base = posixpath.dirname(path)
    return {posixpath.normpath(posixpath.join(base, found)) for found in INCLUDE.findall(text)}


def listed() -> list[str]:
    command = ["git", "ls-files", "-z", "--deduplicate", "--cached", "--others", "--exclude-standard"]
    out = subprocess.run(command, check=True, capture_output=True, text=True, timeout=TIMEOUT).stdout
    return [name for name in out.split("\0") if name and Path(name).is_file()]


def main() -> int:
    paths = listed()
    included = frozenset(
        found
        for path in paths
        if path.endswith(".rs")
        for found in includes(path, Path(path).read_text(errors="replace"))
    )
    packages = frozenset(posixpath.dirname(path) for path in paths if posixpath.basename(path) == "Cargo.toml")
    found = strays(paths, included, packages)
    for path in found:
        print(f"{path}: {WHY}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
