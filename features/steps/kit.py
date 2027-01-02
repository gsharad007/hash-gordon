import base64
import gzip
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path

from behave import given, then, when
from behave.runner import Context

TIMEOUT = 1800
REPO = "repo"

ROOT = Path(__file__).resolve().parents[2]
CHECK = unittest.TestCase()
OUTSIDE = ("REPO_VISIBILITY", "PRIVATE_TERMS", "GITHUB_OUTPUT")
ENV = {
    **{name: value for name, value in os.environ.items() if name not in OUTSIDE},
    "GIT_AUTHOR_NAME": "owner",
    "GIT_AUTHOR_EMAIL": "owner@example.com",
    "GIT_COMMITTER_NAME": "owner",
    "GIT_COMMITTER_EMAIL": "owner@example.com",
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_CONFIG_COUNT": "1",
    "GIT_CONFIG_KEY_0": "protocol.file.allow",
    "GIT_CONFIG_VALUE_0": "always",
}
GIT_IDENTITY = ("GIT_AUTHOR", "GIT_COMMITTER")
AUTHORS = "quality/authors.txt"
DEPENDABOT = "dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>"
AS_ANOTHER_USER = {name: value for name, value in ENV.items() if not name.startswith(GIT_IDENTITY)} | {
    "GIT_CONFIG_COUNT": "2",
    "GIT_CONFIG_KEY_0": "user.name",
    "GIT_CONFIG_VALUE_0": "someone else",
    "GIT_CONFIG_KEY_1": "user.email",
    "GIT_CONFIG_VALUE_1": "someone@example.com",
}
ANOTHER_IN_ENV = ENV | {
    f"{role}_{part}": value
    for role in GIT_IDENTITY
    for part, value in (("NAME", "someone else"), ("EMAIL", "someone@example.com"))
}
PLANTED_CHANGE = "- A planted change."
OWN_DOMAIN = "mail.lan"
PERSON = "alice"
HIDDEN_WORD = "arbez"[::-1]
OWN_RULES = "Rules kept by hand.\n"
UNRELEASED = "## [Unreleased]\n"
LEAN = ":(exclude,attr:filter=lfs)"
DEVIATION_TABS = 5
WORKSPACE_MANIFEST = """[workspace]
members = ["crates/app"]
resolver = "3"

[workspace.dependencies.serde]
version = "1.0"

[workspace.package]
version = "0.0.1"
edition = "2024"
"""
FLAKY = """#!/usr/bin/env bash
printf '%s\\n' "$*" >> "$FAKE_LOG"
case "$*" in
    "$FAKE_FAILS"*) [ "$(grep -c "^$FAKE_FAILS" "$FAKE_LOG")" -gt "$FAKE_TIMES" ] || exit 1 ;;
esac
"""
FAKE_DEPENDABOT = """#!/usr/bin/env bash
printf '%s\\n' "$*" >> "$FAKE_LOG"
case "$*" in
    *"--jq .default_branch") echo main ;;
    *"--jq .user.login") echo "dependabot[bot]" ;;
    *"--jq .head.ref") echo "$FAKE_BRANCH" ;;
    "api -X DELETE "*) [ -z "${FAKE_GONE:-}" ] || { echo "Reference does not exist (HTTP 422)" >&2; exit 1; } ;;
esac
"""
FAKE_RELEASE_GH = """#!/usr/bin/env bash
printf '%s\\n' "$*" >> "$GH_LOG"
case "$*" in
    *"--jq .default_branch") echo main ;;
    *"-X POST"*)
        if [ -e "$GH_REFUSE" ]; then rm "$GH_REFUSE"; echo "refused by GitHub" >&2; exit 1; fi
        echo https://example.com/pull/1 ;;
esac
"""
VERSION_HOOK = """#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$1" > VERSION
"""
ASKING_GIT = """#!/usr/bin/env bash
case " $1 " in
    " ls-remote " | " push ")
        [[ ${GIT_CONFIG_VALUE_0:-} == AUTHORIZATION:* ]] || { echo "the remote asks for the token" >&2; exit 128; } ;;
esac
exec REAL_GIT "$@"
"""
FAILING_HOOK = """#!/usr/bin/env bash
echo "# half" >> ruff.toml
exit 1
"""
FAKE_GH = """#!/usr/bin/env bash
printf '%s\\n' "$@" > "$GH_ARGS"
while [ $# -gt 1 ]; do if [ "$1" = --notes-file ]; then cp "$2" "$GH_NOTES"; fi; shift; done
"""
PACKAGERS = {
    "cargo": '#!/usr/bin/env bash\n[ "$1" = cyclonedx ] || exec "$REAL_CARGO" "$@"\n',
    "7z": '#!/usr/bin/env bash\nprintf zipped > "$3"\n',
    "makensis": '#!/usr/bin/env bash\nfor one; do case $one in -DOUT=*) printf setup > "${one#-DOUT=}" ;; esac; done\n',
}


def runnable(command: tuple[str, ...]) -> tuple[str, ...]:
    if os.name != "nt":
        return command
    if command[0].endswith(".py"):
        return (sys.executable, *command)
    if command[0].endswith(".sh"):
        return (shutil.which("bash") or "bash", *command)
    return command


def run(where: Path, *command: str, env: dict[str, str] = ENV) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        runnable(command), cwd=where, env=env, check=False, capture_output=True, text=True, timeout=TIMEOUT
    )


def git(where: Path, *args: str) -> str:
    done = run(where, "git", *args)
    CHECK.assertEqual(done.returncode, 0, done.stderr)
    return done.stdout


def working_tree() -> list[str]:
    listed = git(ROOT, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", LEAN).split("\0")
    return [name for name in listed if name and (ROOT / name).is_file()]


@dataclass
class World:
    scratch: list[tempfile.TemporaryDirectory[str]] = field(default_factory=list[tempfile.TemporaryDirectory[str]])
    left: dict[str, bytes] = field(default_factory=dict[str, bytes])
    out: str = ""
    code: int = 0
    env: dict[str, str] = field(default_factory=dict[str, str])

    @property
    def kit(self) -> Path:
        return Path(self.scratch[0].name) / "kit"

    @property
    def repo(self) -> Path:
        return self.beside(REPO)

    @property
    def data(self) -> Path:
        return self.beside(f"{REPO}-data")

    def beside(self, name: str) -> Path:
        nested = Path(self.scratch[0].name) / f"{name}-data" / name
        return nested if (nested / ".git").exists() else Path(self.scratch[0].name) / name

    def start(self) -> None:
        for old in self.scratch:
            old.cleanup()
        self.scratch[:] = [tempfile.TemporaryDirectory()]
        self.left.clear()
        self.out = ""
        self.code = 0
        self.env.clear()
        for name in working_tree():
            (self.kit / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, self.kit / name)
        if (self.kit / AUTHORS).is_file():
            (self.kit / AUTHORS).write_text(f"{ENV['GIT_AUTHOR_NAME']} <{ENV['GIT_AUTHOR_EMAIL']}>\n")
        git(self.kit, "init", "-q", "-b", "main")
        git(self.kit, "add", "-A")
        git(self.kit, "commit", "-q", "-m", "Taking the kit")
        self.repo.mkdir()
        git(self.repo, "init", "-q", "-b", "main")

    def adopt(self, *args: str, where: Path | None = None) -> None:
        done = run(where or self.repo, str(self.kit / "scripts/adopt.py"), *args)
        self.code, self.out = done.returncode, done.stdout + done.stderr
        CHECK.assertEqual(done.returncode, 0, self.out)


WORLD = World()


@given("an empty repo")
def an_empty_repo(_context: Context) -> None:
    WORLD.start()


def paths(text: str) -> list[str]:
    return re.split(r", | and ", text)


@given("a repo that took the kit")
def a_repo_that_took_the_kit(_context: Context) -> None:
    WORLD.start()
    WORLD.adopt(".")


@given("an empty repo that says private in quality/visibility.txt")
def an_empty_private_repo(_context: Context) -> None:
    WORLD.start()
    (WORLD.repo / "quality").mkdir()
    (WORLD.repo / "quality/visibility.txt").write_text("private\n")


@given("a private repo that took the kit")
def a_private_repo_that_took_the_kit(context: Context) -> None:
    an_empty_private_repo(context)
    WORLD.adopt(".")


@when("it turns public and takes the kit again")
def it_turns_public(_context: Context) -> None:
    (WORLD.repo / "quality/visibility.txt").unlink()
    WORLD.adopt(".")


@then("it has none of {listed}")
def it_has_none_of(_context: Context, listed: str) -> None:
    for path in paths(listed):
        CHECK.assertFalse((WORLD.repo / path).exists(), path)


@then("its data repo has the kit's {listed}")
def data_has_the_kits(_context: Context, listed: str) -> None:
    for path in paths(listed):
        CHECK.assertEqual((WORLD.data / path).read_bytes(), (WORLD.kit / path).read_bytes(), path)


@then("its data repo has none of {listed}")
def data_has_none_of(_context: Context, listed: str) -> None:
    for path in paths(listed):
        CHECK.assertFalse((WORLD.data / path).exists(), path)


@then("it has no data repo")
def it_has_no_data_repo(_context: Context) -> None:
    CHECK.assertFalse(WORLD.data.exists())


@then("the report says {path} moved to the data repo")
def report_moved(_context: Context, path: str) -> None:
    CHECK.assertIn(f"{path}: moved to the data repo\n", WORLD.out)


@then("the report says {path} is to be moved by hand")
def report_move_by_hand(_context: Context, path: str) -> None:
    CHECK.assertIn(f"{path}: changed here, and it belongs in the data repo now: move it there by hand\n", WORLD.out)


@given("its data repo's verify skill has no row for {script}")
def skill_lost_a_row(_context: Context, script: str) -> None:
    skill = WORLD.data / ".claude/skills/verify/SKILL.md"
    lines = skill.read_text().splitlines(keepends=True)
    skill.write_text("".join(line for line in lines if script not in line))


@given("its data repo holds it as a submodule")
@when("its data repo holds it as a submodule")
def the_data_repo_holds_it(_context: Context) -> None:
    WORLD.repo.rename(WORLD.data / "repo")


@given("its data repo deleted {path}")
def data_deleted(_context: Context, path: str) -> None:
    (WORLD.data / path).unlink()


@given("it keeps notes in {path}")
def it_keeps_notes(_context: Context, path: str) -> None:
    (WORLD.repo / path).parent.mkdir(parents=True, exist_ok=True)
    (WORLD.repo / path).write_text("# Notes\n")


@given("it has a crate whose code includes its README.md and docs/add.md")
def a_crate_with_included_docs(_context: Context) -> None:
    crate = WORLD.repo / "crates/demo"
    (crate / "src").mkdir(parents=True)
    (crate / "docs").mkdir()
    (crate / "Cargo.toml").write_text('[package]\nname = "demo"\n')
    (crate / "README.md").write_text("Adds numbers.\n")
    (crate / "docs/add.md").write_text("Adds two numbers.\n")
    (crate / "src/lib.rs").write_text(
        '#![doc = include_str!("../README.md")]\n\n#[doc = include_str!("../docs/add.md")]\npub fn add() {}\n'
    )


@given("it changed {path}")
def it_changed(_context: Context, path: str) -> None:
    with (WORLD.repo / path).open("a") as file:
        file.write("\n")
    WORLD.left[path] = (WORLD.repo / path).read_bytes()


@given("it deleted {path}")
def it_deleted(_context: Context, path: str) -> None:
    (WORLD.repo / path).unlink()


@given("it has its own {path}")
def it_has_its_own(_context: Context, path: str) -> None:
    (WORLD.repo / path).write_text("its own\n")
    WORLD.left[path] = (WORLD.repo / path).read_bytes()


@given("it says private in quality/visibility.txt and keeps notes naming a home directory")
def keeps_private_notes(_context: Context) -> None:
    (WORLD.repo / "quality/visibility.txt").write_text("private\n")
    (WORLD.repo / "notes.md").write_text(f"Clone it into /home/{PERSON}/src.\n")


@then("the selftest of its private check passes there")
def selftest_of_private_passes(_context: Context) -> None:
    done = run(WORLD.repo, "scripts/check/selftest.sh", "private")
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@when("the kit changes {path}")
def the_kit_changes(_context: Context, path: str) -> None:
    with (WORLD.kit / path).open("a") as file:
        file.write("\n\n")
    git(WORLD.kit, "commit", "-q", "-am", f"Changing {path}")


@when("it takes the kit")
@when("it takes the kit again")
def it_takes_the_kit(_context: Context) -> None:
    WORLD.adopt(".")


@when("it takes the kit with --dry-run")
def it_takes_the_kit_dry(_context: Context) -> None:
    WORLD.adopt("--dry-run", ".")


@when("it takes only {paths}")
def it_takes_only(_context: Context, paths: str) -> None:
    WORLD.adopt(".", *paths.split(" and "))


@when("it keeps its docs beside its code and takes only {paths}")
def it_keeps_docs_and_takes_only(_context: Context, paths: str) -> None:
    WORLD.adopt("--no-data", ".", *paths.split(" and "))


@then("it has the kit's {path}")
def it_has_the_kits(_context: Context, path: str) -> None:
    CHECK.assertEqual((WORLD.repo / path).read_bytes(), (WORLD.kit / path).read_bytes())


@then("it has no {path}")
def it_has_no(_context: Context, path: str) -> None:
    CHECK.assertFalse((WORLD.repo / path).exists(), path)


@then("its {path} is as it left it")
def as_it_left_it(_context: Context, path: str) -> None:
    CHECK.assertEqual((WORLD.repo / path).read_bytes(), WORLD.left[path])


@then("none of the kit's own files came with it")
def no_own_files(_context: Context) -> None:
    own = (WORLD.kit / "quality/own.txt").read_text().split()
    CHECK.assertTrue(own)
    template = WORLD.kit / "quality/templates/data"
    started = {str(path.relative_to(template)) for path in template.rglob("*") if path.is_file()}
    for path in own:
        places = [WORLD.repo / path] + ([] if path in started else [WORLD.data / path])
        for here in places:
            CHECK.assertFalse(here.exists() and here.read_bytes() == (WORLD.kit / path).read_bytes(), here)


@then("its CLAUDE.md loads AGENTS.md")
def claude_loads_agents(_context: Context) -> None:
    CHECK.assertEqual((WORLD.repo / "CLAUDE.md").read_text(), "@AGENTS.md\n")


@then("quality/adopted.txt names the kit's commit")
def record_names_the_commit(_context: Context) -> None:
    first = (WORLD.repo / "quality/adopted.txt").read_text().splitlines()[0]
    CHECK.assertEqual(first.split("\t")[:2], ["from", git(WORLD.kit, "rev-parse", "HEAD").strip()])


@then("{check} passes there")
def passes_there(_context: Context, check: str) -> None:
    done = run(WORLD.repo, check)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@then("{name}'s ruleset blocks only deletion and force pushes")
def a_ruleset_keeps_direct_pushes(_context: Context, name: str) -> None:
    rules = json.loads((WORLD.beside(name) / "quality/ruleset.json").read_text())["rules"]
    CHECK.assertEqual([rule["type"] for rule in rules], ["deletion", "non_fast_forward"])


@then("the report says to name who approves deviations")
def report_names_approvers(_context: Context) -> None:
    CHECK.assertIn("next: list who approves deviations in .github/CODEOWNERS", WORLD.out)


@then("{check} fails there, naming {text}")
def fails_there(_context: Context, check: str, text: str) -> None:
    done = run(WORLD.repo, *check.split())
    CHECK.assertNotEqual(done.returncode, 0)
    CHECK.assertIn(text, done.stdout + done.stderr)


@when("its owners approve the deviations the kit brought")
def owners_approve(_context: Context) -> None:
    rows = (WORLD.repo / "quality/deviations.txt").read_text().splitlines()
    approvers = sorted({row.split("\t")[4] for row in rows if row.count("\t") == DEVIATION_TABS})
    (WORLD.repo / ".github/CODEOWNERS").write_text(f"* {' '.join(f'@{name}' for name in approvers)}\n")


@then("the report says {path} would be added")
def report_would_add(_context: Context, path: str) -> None:
    CHECK.assertIn(f"{path}: added\n", WORLD.out)
    CHECK.assertIn("would take the kit", WORLD.out)


@then("the report says {path} was ported, with the diff to read")
def report_ported(_context: Context, path: str) -> None:
    line = next((line for line in WORLD.out.splitlines() if line.startswith(f"{path}: ported")), "")
    CHECK.assertRegex(line, rf"git diff [0-9a-f]+\.\.[0-9a-f]+ -- {path}\)$")


@then("the report says {path} was left as is")
def report_left_as_is(_context: Context, path: str) -> None:
    CHECK.assertIn(f"{path}: left as is", WORLD.out)


@given("a copy of this repo, with a change under Unreleased and no Cargo.toml")
def copy_with_a_change(_context: Context) -> None:
    WORLD.start()
    (WORLD.kit / "Cargo.toml").unlink(missing_ok=True)
    changelog = WORLD.kit / "CHANGELOG.md"
    # WHY: what this repo has released must not decide which versions the copy may release
    changelog.write_text(f"# Changelog\n\n{UNRELEASED}\n### Fixed\n\n{PLANTED_CHANGE}\n")
    git(WORLD.kit, "add", "-A")
    git(WORLD.kit, "commit", "-q", "-m", "Planting a change")


@given("a copy ready to release, with a change under Unreleased and no Cargo.toml")
def copy_ready_to_release(context: Context) -> None:
    copy_with_a_change(context)
    (WORLD.kit / "scripts/verify.sh").write_text("#!/usr/bin/env bash\nexit 0\n")
    git(WORLD.kit, "commit", "-q", "--allow-empty", "-am", "Planting a change")
    origin = WORLD.beside("origin.git")
    git(WORLD.kit, "init", "-q", "--bare", "-b", "main", str(origin))
    git(WORLD.kit, "remote", "add", "origin", str(origin))
    git(WORLD.kit, "push", "-q", "-u", "origin", "main")
    where = Path(WORLD.scratch[0].name)
    (where / "release-bin").mkdir()
    (where / "release-bin/gh").write_text(FAKE_RELEASE_GH)
    (where / "release-bin/gh").chmod(0o755)
    WORLD.env.update(
        PATH=f"{where / 'release-bin'}:{ENV['PATH']}",
        GH_LOG=str(where / "gh-log"),
        GH_REFUSE=str(where / "gh-refuse"),
    )


def release_in_kit(*args: str, env: dict[str, str] = AS_ANOTHER_USER) -> subprocess.CompletedProcess[str]:
    return run(WORLD.kit, "scripts/release.sh", *args, env=env | WORLD.env)


@given("a copy of this repo with a Cargo workspace of one library")
def a_library_workspace(_context: Context) -> None:
    WORLD.start()
    crate = WORLD.kit / "crates/core"
    (crate / "src").mkdir(parents=True)
    (WORLD.kit / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/core"]\nresolver = "3"\n')
    (crate / "Cargo.toml").write_text('[package]\nname = "core"\nversion = "0.1.0"\nedition = "2024"\n')
    (crate / "src/lib.rs").write_text("")


@given("a copy of this repo with a Cargo workspace whose dependency table names a version first")
def a_workspace_with_a_dependency_table(context: Context) -> None:
    copy_ready_to_release(context)
    crate = WORLD.kit / "crates/app"
    (crate / "src").mkdir(parents=True)
    (WORLD.kit / "Cargo.toml").write_text(WORKSPACE_MANIFEST)
    (crate / "Cargo.toml").write_text('[package]\nname = "app"\nversion.workspace = true\nedition.workspace = true\n')
    (crate / "src/lib.rs").write_text("")
    done = run(WORLD.kit, "cargo", "generate-lockfile", "--offline")
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    git(WORLD.kit, "add", "-A")
    git(WORLD.kit, "commit", "-q", "-m", "Adding a workspace")
    git(WORLD.kit, "push", "-q", "origin", "main")


@given("a copy of this repo with a built program")
def a_built_program(context: Context) -> None:
    a_workspace_with_a_dependency_table(context)
    (WORLD.kit / "crates/app/src/main.rs").write_text("fn main() {}\n")
    built = WORLD.kit / "target/release"
    built.mkdir(parents=True)
    for name in ("app", "app.exe"):
        (built / name).write_text(name)


def faked(tools: dict[str, str]) -> dict[str, str]:
    fakes = WORLD.beside("fakes")
    fakes.mkdir(exist_ok=True)
    for tool, script in tools.items():
        (fakes / tool).write_text(script)
        (fakes / tool).chmod(0o755)
    return {**ENV, "PATH": f"{fakes}{os.pathsep}{ENV['PATH']}", "REAL_CARGO": str(shutil.which("cargo"))}


@when("the copy builds the extension")
def the_copy_builds_the_extension(_context: Context) -> None:
    env = faked({"cargo": "#!/usr/bin/env bash\n", "wasm-bindgen": "#!/usr/bin/env bash\n"})
    done = run(WORLD.kit, "scripts/build-extension.sh", env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@then("the extension it built says {version}")
def the_extension_says(_context: Context, version: str) -> None:
    manifest = json.loads((WORLD.kit / "dist/extension/manifest.json").read_text())
    CHECK.assertEqual(manifest["version"], version)


@when("the copy packages it for {system}")
def the_copy_packages(_context: Context, system: str) -> None:
    env = faked(PACKAGERS)
    suffix = [".exe"] if system == "windows" else []
    shutil.rmtree(WORLD.kit / "dist", ignore_errors=True)
    done = run(WORLD.kit, "scripts/package.sh", "main", system, *suffix, env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@then("its checksums match the files made: {endings}")
def checksums_match(_context: Context, endings: str) -> None:
    files = [one for one in (WORLD.kit / "dist").iterdir() if one.is_file()]
    listing = next(one for one in files if one.suffix == ".sha256")
    listed = {name.lstrip("*"): value for value, name in map(str.split, listing.read_text().splitlines())}
    made = {one.name: hashlib.sha256(one.read_bytes()).hexdigest() for one in files if one != listing}
    CHECK.assertEqual(listed, made)
    CHECK.assertEqual(len(made), len(endings.split(" and ")))
    CHECK.assertTrue(all(any(name.endswith(end) for name in made) for end in endings.split(" and ")), made)


@given("a package for Linux")
def a_linux_package(_context: Context) -> None:
    WORLD.start()
    package = WORLD.beside("package")
    package.mkdir()
    shutil.copy2(WORLD.kit / "scripts/install-linux.sh", package / "install.sh")
    for name in ("hash-gordon", "hash-gordon-host", "hash-gordon-watch", "hash-gordon-tray"):
        (package / name).write_text('#!/bin/sh\necho "$@" >> "$HOME/asked"\n')


def installed(home: str, *args: str, display: str = "") -> None:
    where = WORLD.beside(home)
    env = {
        **ENV,
        "HOME": str(where),
        "XDG_CONFIG_HOME": "",
        "XDG_DATA_HOME": "",
        "DISPLAY": display,
        "WAYLAND_DISPLAY": "",
    }
    done = run(WORLD.beside("package"), "bash", "install.sh", *args, env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    WORLD.left = {"entry": b""}
    WORLD.out = done.stdout
    entry = where / ".config/autostart/hash-gordon.desktop"
    if entry.is_file():
        WORLD.left["entry"] = entry.read_bytes()


@when("it is installed under a home named {home} with --no-start")
def installed_without_start(_context: Context, home: str) -> None:
    installed(home, "--no-start")


@when("it is installed under a home named {home}")
def installed_under(_context: Context, home: str) -> None:
    installed(home)


@when("it is installed on a desktop under a home named {home}")
def installed_on_a_desktop(_context: Context, home: str) -> None:
    installed(home, display=":0")


@then("the tray under {home} was started")
def tray_was_started(_context: Context, home: str) -> None:
    asked = WORLD.beside(home) / "asked"
    for _ in range(100):
        if "" in asked.read_text().splitlines():
            return
        time.sleep(0.05)
    CHECK.fail(asked.read_text())


@when("it is uninstalled under a home named {home}")
def uninstalled_under(_context: Context, home: str) -> None:
    installed(home, "--uninstall")


@then('the programs under {home} were last asked to "{first}", "{second}" and "{third}"')
def last_asked(_context: Context, home: str, first: str, second: str, third: str) -> None:
    asked = (WORLD.beside(home) / "asked").read_text().splitlines()
    CHECK.assertEqual(asked[-3:], [first, second, third])


@then("it starts at login")
def starts_at_login(_context: Context) -> None:
    CHECK.assertIn(b'hash-gordon-tray"\n', WORLD.left["entry"])


@then("it does not start at login")
def does_not_start(_context: Context) -> None:
    CHECK.assertEqual(WORLD.left["entry"], b"")


@then("its Cargo.toml sets the workspace version to {version} and keeps the dependency at {dependency}")
def workspace_version_set(_context: Context, version: str, dependency: str) -> None:
    expected = WORKSPACE_MANIFEST.replace('"0.0.1"', f'"{version}"').replace('"1.0"', f'"{dependency}"')
    CHECK.assertEqual(git(WORLD.kit, "show", "HEAD:Cargo.toml"), expected)


@when("the library gains a binary")
def the_library_gains_a_binary(_context: Context) -> None:
    (WORLD.kit / "crates/core/src/main.rs").write_text("fn main() {}\n")


@then("{script} says {text} in the copy")
def says_in_the_copy(_context: Context, script: str, text: str) -> None:
    done = run(WORLD.kit, *script.split())
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    CHECK.assertEqual(done.stdout.strip(), text)


@given("the copy already has the tag {tag}")
def the_copy_has_a_tag(_context: Context, tag: str) -> None:
    git(WORLD.kit, "tag", tag)


@when("the copy tries to release {version:S}")
def the_copy_tries_to_release(_context: Context, version: str) -> None:
    done = release_in_kit(version)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@when("the copy tries to release {version:S} on the branch {branch}")
def the_copy_tries_to_release_on(_context: Context, version: str, branch: str) -> None:
    done = release_in_kit(version, branch)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@then("it is refused, naming {text}")
def it_is_refused(_context: Context, text: str) -> None:
    CHECK.assertNotEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertIn(text, WORLD.out)


@then("the copy has nothing new to commit")
def the_copy_has_nothing_new(_context: Context) -> None:
    CHECK.assertEqual(git(WORLD.kit, "status", "--porcelain"), "")


def released(*args: str, env: dict[str, str] = AS_ANOTHER_USER) -> None:
    done = release_in_kit(*args, env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@when("the copy releases {version:S}")
def the_kit_releases(_context: Context, version: str) -> None:
    released(version)


@when("the copy releases {version:S} on the branch {branch}")
def the_kit_releases_on(_context: Context, version: str, branch: str) -> None:
    released(version, branch)


@when("with someone else named in its environment, the copy releases {version}")
def the_kit_releases_with_another_in_env(_context: Context, version: str) -> None:
    released(version, env=ANOTHER_IN_ENV)


@given("the copy is on the branch {branch}")
def the_copy_is_on(_context: Context, branch: str) -> None:
    git(WORLD.kit, "switch", "-q", "-c", branch)


@given("its quality/set-version.sh writes the version to VERSION")
def its_own_version_hook(_context: Context) -> None:
    (WORLD.kit / "quality/set-version.sh").write_text(VERSION_HOOK)
    git(WORLD.kit, "commit", "-q", "-am", "Setting the version file")
    git(WORLD.kit, "push", "-q", "origin", "main")


@then("its last commit holds VERSION saying {version}")
def last_commit_holds_version(_context: Context, version: str) -> None:
    CHECK.assertEqual(git(WORLD.kit, "show", "HEAD:VERSION"), f"{version}\n")
    CHECK.assertEqual(git(WORLD.kit, "status", "--porcelain"), "")


@given("GitHub refuses the next pull request")
def the_release_is_refused(_context: Context) -> None:
    Path(WORLD.env["GH_REFUSE"]).write_text("")


@then("the copy is on the branch {branch}, pushed to its remote")
def on_a_pushed_branch(_context: Context, branch: str) -> None:
    CHECK.assertEqual(git(WORLD.kit, "rev-parse", "--abbrev-ref", "HEAD").strip(), branch)
    CHECK.assertEqual(
        git(WORLD.beside("origin.git"), "rev-parse", f"refs/heads/{branch}"), git(WORLD.kit, "rev-parse", "HEAD")
    )


@then('a pull request from {branch} into main is opened, titled "{title}"')
def pull_request_opened(_context: Context, branch: str, title: str) -> None:
    asked = [line for line in Path(WORLD.env["GH_LOG"]).read_text().splitlines() if "-X POST" in line]
    for field_ in (f"title={title}", f"head={branch}", "base=main"):
        CHECK.assertIn(field_, asked[-1])


@then("the copy has no tag {tag}")
def the_copy_has_no_tag(_context: Context, tag: str) -> None:
    CHECK.assertEqual(git(WORLD.kit, "tag", "--list", tag), "")


@given("the remote already has the tag {tag}")
def the_remote_has_a_tag(_context: Context, tag: str) -> None:
    git(WORLD.beside("origin.git"), "tag", tag, "main")


@when("its pull request is merged and main moves on")
def merged_and_moved_on(_context: Context) -> None:
    branch = git(WORLD.kit, "rev-parse", "--abbrev-ref", "HEAD").strip()
    git(WORLD.kit, "switch", "-q", "main")
    git(WORLD.kit, "merge", "-q", "--no-ff", "-m", "Merging the release", branch)
    WORLD.env["MERGE"] = git(WORLD.kit, "rev-parse", "HEAD").strip()
    git(WORLD.kit, "commit", "-q", "--allow-empty", "-m", "Adding a later change")
    git(WORLD.kit, "push", "-q", "origin", "main")


@then("after the merge scripts/release-tag.sh names {name}")
def release_tag_names(_context: Context, name: str) -> None:
    done = run(WORLD.kit, "scripts/release-tag.sh", env=AS_ANOTHER_USER | WORLD.env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    expected = "tag=" if name == "no tag" else f"tag={name}"
    CHECK.assertIn(expected, done.stdout.splitlines(), done.stdout)


@then("{tag} is an annotated tag on the merge, by its author, on the remote")
def tag_on_the_merge(_context: Context, tag: str) -> None:
    origin = WORLD.beside("origin.git")
    CHECK.assertEqual(git(origin, "cat-file", "-t", tag).strip(), "tag")
    CHECK.assertEqual(git(origin, "rev-parse", f"{tag}^{{commit}}").strip(), WORLD.env["MERGE"])
    tagger = git(origin, "for-each-ref", "--format=%(taggername) %(taggeremail)", f"refs/tags/{tag}")
    CHECK.assertEqual(tagger, git(origin, "log", "-1", "--format=%an <%ae>", WORLD.env["MERGE"]))


@when("the remote answers only a call that carries the token")
def the_remote_wants_the_token(_context: Context) -> None:
    wrapper = Path(WORLD.scratch[0].name) / "release-bin/git"
    real = shutil.which("git")
    wrapper.write_text(ASKING_GIT.replace("REAL_GIT", shlex.quote(str(real))))
    wrapper.chmod(0o755)
    WORLD.env.update({"GH_TOKEN": "planted"})


def commit_and_push(message: str) -> None:
    git(WORLD.kit, "commit", "-q", "-am", message)
    git(WORLD.kit, "push", "-q", "origin", "main")


@when("{version} is merged, taken back and merged again")
def merged_taken_back_and_merged(_context: Context, version: str) -> None:
    changelog = WORLD.kit / "CHANGELOG.md"
    before = changelog.read_text()
    after = before.replace(UNRELEASED, f"{UNRELEASED}\n## [{version}] - 2026-01-01\n", 1)
    for text, message in ((after, "Releasing it"), (before, "Taking it back"), (after, "Releasing it again")):
        changelog.write_text(text)
        commit_and_push(message)
    WORLD.env["MERGE"] = git(WORLD.kit, "rev-parse", "HEAD").strip()


@given("the copy has no CHANGELOG.md")
def the_copy_has_no_changelog(_context: Context) -> None:
    (WORLD.kit / "CHANGELOG.md").unlink()
    commit_and_push("Removing the changelog")


@when("a fix is committed on top of the release")
def a_fix_on_top(_context: Context) -> None:
    git(WORLD.kit, "commit", "-q", "--allow-empty", "-m", "Fixing a check")


@given("its quality/set-version.sh fails after writing to a tracked file")
def a_failing_version_hook(_context: Context) -> None:
    (WORLD.kit / "quality/set-version.sh").write_text(FAILING_HOOK)
    commit_and_push("Planting a change")


@then("the copy is on the branch {branch}")
def the_copy_is_still_on(_context: Context, branch: str) -> None:
    CHECK.assertEqual(git(WORLD.kit, "rev-parse", "--abbrev-ref", "HEAD").strip(), branch)


@when("the copy amends its last commit with a file that is not ASCII")
def amend_with_a_file_that_is_not_ascii(_context: Context) -> None:
    (WORLD.kit / "planted.txt").write_bytes("Planted \u2014 dash\n".encode())
    git(WORLD.kit, "add", "planted.txt")
    done = run(WORLD.kit, "scripts/commit.sh", "--amend")
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@given("the copy has a Lean build in .lake and a file nobody added, notes.txt")
def a_lean_build_and_a_stray_file(_context: Context) -> None:
    (WORLD.kit / ".lake/build").mkdir(parents=True)
    (WORLD.kit / ".lake/build/Proofs.olean").write_bytes(b"built")
    (WORLD.kit / "notes.txt").write_text("A note nobody meant to commit.\n")


@when('the copy commits "{subject}"')
def the_copy_commits(_context: Context, subject: str) -> None:
    done = run(WORLD.kit, "scripts/commit.sh", subject)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@then("the refusal does not name {path}")
def refusal_does_not_name(_context: Context, path: str) -> None:
    CHECK.assertNotIn(path, WORLD.out)


@then("the checks refuse it")
def the_checks_refuse_it(_context: Context) -> None:
    CHECK.assertNotEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertIn("non-ASCII bytes above", WORLD.out)


@given("app, a clone of a repo whose default branch is {branch}")
def a_clone(_context: Context, branch: str) -> None:
    WORLD.start()
    origin = WORLD.beside("origin.git")
    git(WORLD.kit, "init", "-q", "--bare", "-b", branch, str(origin))
    git(WORLD.kit, "push", "-q", str(origin), f"HEAD:refs/heads/{branch}")
    git(WORLD.kit, "clone", "-q", str(origin), str(WORLD.beside("app")))


@given("app, a repo pushed to a new remote as the branch {branch}")
def a_pushed_branch(_context: Context, branch: str) -> None:
    WORLD.start()
    origin = WORLD.beside("origin.git")
    app = WORLD.kit.rename(WORLD.beside("app"))
    git(app, "init", "-q", "--bare", str(origin))
    git(app, "remote", "add", "origin", str(origin))
    git(app, "push", "-q", "-u", "origin", f"HEAD:refs/heads/{branch}")
    CHECK.assertNotEqual(run(app, "git", "rev-parse", "--verify", "--quiet", "origin/HEAD").returncode, 0)


@when('app commits "{subject}"')
def app_commits(_context: Context, subject: str) -> None:
    git(WORLD.beside("app"), "commit", "-q", "--allow-empty", "-m", subject)


def as_identity(identity: str) -> dict[str, str]:
    name, email = identity.removesuffix(">").split(" <")
    return {f"{role}_{part}": value for role in GIT_IDENTITY for part, value in (("NAME", name), ("EMAIL", email))}


@given("app lists only {identity} in quality/authors.txt")
def app_lists_authors(_context: Context, identity: str) -> None:
    app = WORLD.beside("app")
    (app / AUTHORS).write_text(f"{identity}\n")
    git(app, "add", AUTHORS)
    git(app, "commit", "-q", "--allow-empty", "-m", "Listing who may commit")


@when('{identity} commits "{message}" in app')
def someone_commits(_context: Context, identity: str, message: str) -> None:
    done = run(
        WORLD.beside("app"), "git", "commit", "-q", "--allow-empty", "-m", message, env=ENV | as_identity(identity)
    )
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@when("Dependabot commits an update in app")
def dependabot_commits(_context: Context) -> None:
    body = "Bumps ruff from 1 to 2.\n\nSigned-off-by: dependabot[bot] <support@github.com>"
    env = ENV | as_identity(DEPENDABOT) | {"GIT_COMMITTER_NAME": "GitHub", "GIT_COMMITTER_EMAIL": "noreply@github.com"}
    done = run(WORLD.beside("app"), "git", "commit", "-q", "--allow-empty", "-m", "Bump ruff", "-m", body, env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


def pull_request(author: str, title: str) -> subprocess.CompletedProcess[str]:
    env = ENV | {"PR_AUTHOR": author, "PR_TITLE": title, "PR_BODY": "Bumps ruff.\nSee the notes."}
    return run(ROOT, "scripts/check/pr.sh", env=env)


@then('scripts/check/pr.sh passes a pull request by {author} titled "{title}"')
def pull_request_passes(_context: Context, author: str, title: str) -> None:
    done = pull_request(author, title)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@then('scripts/check/pr.sh fails a pull request by {author} titled "{title}"')
def pull_request_fails(_context: Context, author: str, title: str) -> None:
    done = pull_request(author, title)
    CHECK.assertNotEqual(done.returncode, 0, done.stdout + done.stderr)


@when("app maps {stranger} to {owner} with scripts/fix_git_authors.py --apply")
def app_maps_authors(_context: Context, stranger: str, owner: str) -> None:
    config = WORLD.beside("authors.json")
    origin = str(WORLD.beside("origin.git"))
    config.write_text(json.dumps({"origin": origin, "map": {stranger: owner}, "keep": []}))
    done = run(WORLD.beside("app"), "scripts/fix_git_authors.py", "--config", str(config), "--apply")
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


def subject(text: str) -> subprocess.CompletedProcess[str]:
    command = ["scripts/message.sh", "subject"]
    return subprocess.run(
        command, cwd=WORLD.kit, env=ENV, input=text, check=False, capture_output=True, text=True, timeout=TIMEOUT
    )


def message_check(kind: str, text: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        runnable(("scripts/message.sh", kind)),
        cwd=WORLD.kit,
        env=ENV,
        input=text,
        check=False,
        capture_output=True,
        text=True,
        timeout=TIMEOUT,
    )


@then('scripts/message.sh takes "{text}" as a branch')
def takes_a_branch(_context: Context, text: str) -> None:
    done = message_check("branch", text)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@then('scripts/message.sh refuses "{text}" as a branch, naming {reason}')
def refuses_a_branch(_context: Context, text: str, reason: str) -> None:
    done = message_check("branch", text)
    CHECK.assertNotEqual(done.returncode, 0, done.stdout)
    CHECK.assertIn(reason, done.stdout + done.stderr)


def pr_from(branch: str) -> subprocess.CompletedProcess[str]:
    env = ENV | {"PR_TITLE": "Adding a note", "PR_BODY": "Adding a note", "PR_BRANCH": branch}
    return run(WORLD.kit, "scripts/check/pr.sh", env=env)


@then("scripts/check/pr.sh fails a pull request from the branch {branch}")
def pr_branch_fails(_context: Context, branch: str) -> None:
    CHECK.assertNotEqual(pr_from(branch).returncode, 0)


@then("scripts/check/pr.sh passes a pull request from the branch {branch}")
def pr_branch_passes(_context: Context, branch: str) -> None:
    done = pr_from(branch)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


def hooked_commit(where: str, name: str, content: str, message: str) -> subprocess.CompletedProcess[str]:
    repo = WORLD.beside(where)
    text = content.encode("ascii", "backslashreplace").decode("unicode_escape")
    (repo / name).write_text(f"{text}\n", encoding="utf-8")
    git(repo, "add", name)
    done = run(repo, "git", "commit", "-q", "-m", message.replace("\\n", "\n"))
    if done.returncode != 0:
        git(repo, "rm", "-q", "-f", "--cached", name)
    return done


@then('{where} refuses a commit of "{name}" holding "{content}" saying "{message}", naming {reason}')
def refuses_commit(_context: Context, where: str, name: str, content: str, message: str, reason: str) -> None:
    done = hooked_commit(where, name, content, message)
    CHECK.assertNotEqual(done.returncode, 0, done.stdout)
    CHECK.assertIn(reason, done.stdout + done.stderr)


@then('{where} takes a commit of "{name}" holding "{content}" saying "{message}"')
def takes_commit(_context: Context, where: str, name: str, content: str, message: str) -> None:
    done = hooked_commit(where, name, content, message)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@when('{where} commits "{subject}" without its hooks')
def commits_without_hooks(_context: Context, where: str, subject: str) -> None:
    git(WORLD.beside(where), "commit", "-q", "--no-verify", "--allow-empty", "-m", subject)


@then("{where} refuses to push the branch {branch}, naming {reason}")
def refuses_push(_context: Context, where: str, branch: str, reason: str) -> None:
    done = run(WORLD.beside(where), "git", "push", "origin", f"HEAD:refs/heads/{branch}")
    CHECK.assertNotEqual(done.returncode, 0, done.stdout)
    CHECK.assertIn(reason, done.stdout + done.stderr)


@then('scripts/message.sh takes "{text}" as a subject')
def message_takes(_context: Context, text: str) -> None:
    done = subject(text)
    CHECK.assertEqual(done.returncode, 0, done.stdout)


@then('scripts/message.sh refuses "{text}" as a subject, naming {reason}')
def message_refuses(_context: Context, text: str, reason: str) -> None:
    done = subject(text)
    CHECK.assertNotEqual(done.returncode, 0)
    CHECK.assertIn(reason, done.stdout)


@then("its changelog dates {version} today")
def changelog_dates_today(_context: Context, version: str) -> None:
    today = datetime.now(UTC).date().isoformat()
    CHECK.assertIn(f"{UNRELEASED}\n## [{version}] - {today}\n", (WORLD.kit / "CHANGELOG.md").read_text())


@then('its last commit is "{subject}"')
def last_commit_is(_context: Context, subject: str) -> None:
    CHECK.assertEqual(git(WORLD.kit, "log", "-1", "--format=%s").strip(), subject)


@then("that commit is by the repo's owner, not the user git is set up with")
def release_by_the_owner(_context: Context) -> None:
    people = git(WORLD.kit, "log", "-1", "--format=%an <%ae>, %cn <%ce>").strip()
    CHECK.assertEqual(people, "owner <owner@example.com>, owner <owner@example.com>")


@then("the notes for {version} list the change")
def notes_list_the_change(_context: Context, version: str) -> None:
    done = run(WORLD.kit, "scripts/changelog.py", "notes", version)
    CHECK.assertEqual(done.returncode, 0, done.stderr)
    CHECK.assertIn(PLANTED_CHANGE, done.stdout)


@then("publishing {tag} creates a release with those notes and no packages")
def publishing_creates_a_release(_context: Context, tag: str) -> None:
    where = Path(WORLD.scratch[0].name)
    (where / "bin").mkdir()
    (where / "bin/gh").write_text(FAKE_GH)
    (where / "bin/gh").chmod(0o755)
    args, notes = where / "gh-args", where / "gh-notes"
    env = {**ENV, "PATH": f"{where / 'bin'}:{ENV['PATH']}", "GH_ARGS": str(args), "GH_NOTES": str(notes)}
    head = git(WORLD.kit, "rev-parse", "HEAD").strip()
    done = run(WORLD.kit, "scripts/publish-release.sh", tag, head, "dist", env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    sent = args.read_text().splitlines()
    CHECK.assertEqual(sent[:7], ["release", "create", tag, "--target", head, "--title", tag])
    CHECK.assertEqual(sent[7], "--notes-file")
    CHECK.assertEqual(len(sent), 9)
    CHECK.assertIn(PLANTED_CHANGE, notes.read_text())


def a_public_copy() -> Path:
    WORLD.start()
    app = WORLD.kit.rename(WORLD.beside("app"))
    (app / "quality/visibility.txt").unlink(missing_ok=True)
    git(app, "add", "-A")
    git(app, "commit", "-q", "--allow-empty", "-m", "Declaring the repo public")
    return app


def an_app() -> Path:
    WORLD.start()
    app = WORLD.beside("app")
    app.mkdir()
    git(app, "init", "-q", "-b", "main")
    return app


@given("a public repo app, a copy of the kit")
def a_public_repo(_context: Context) -> None:
    a_public_copy()


@given("an empty public repo app")
def an_empty_public_repo(_context: Context) -> None:
    an_app()


@given("a public repo app with its data repo")
def a_public_repo_with_its_data_repo(_context: Context) -> None:
    taken_and_pushed()
    nest()


@when("app takes the kit")
def app_takes_the_kit(_context: Context) -> None:
    WORLD.adopt(".", where=WORLD.beside("app"))


@when("app takes the kit with its data repo in {path}")
def app_takes_the_kit_with_data(_context: Context, path: str) -> None:
    app = WORLD.beside("app")
    (app / path).resolve().parent.mkdir(parents=True, exist_ok=True)
    done = run(app, str(WORLD.kit / "scripts/adopt.py"), "--data", path, ".")
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@given("app has a branch named {branch}")
def app_has_a_branch(_context: Context, branch: str) -> None:
    git(WORLD.beside("app"), "branch", branch)


def public_ref(data: str, wanted: str, event: str, branch: str) -> str:
    env = ENV | {"PUBLIC_REMOTE": str(WORLD.beside("app")), "TOKEN": "unused"}
    done = run(WORLD.beside(data), "scripts/public-ref.sh", wanted, event, branch, env=env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    return done.stdout.strip().removeprefix("ref=")


@then("on a push to {branch} {data}'s CI checks app at its default branch")
def push_checks_the_default_branch(_context: Context, branch: str, data: str) -> None:
    CHECK.assertEqual(public_ref(data, "", "push", branch), "")


@then("on a push to {branch} {data}'s CI checks app at {ref}")
def push_checks_the_branch(_context: Context, branch: str, data: str, ref: str) -> None:
    CHECK.assertEqual(public_ref(data, "", "push", branch), ref)


@then("on a run asked for {wanted} {data}'s CI checks app at {ref}")
def dispatch_checks_the_ref(_context: Context, wanted: str, data: str, ref: str) -> None:
    CHECK.assertEqual(public_ref(data, wanted, "workflow_dispatch", "main"), ref)


@then("{data} sits beside app and says private in quality/visibility.txt")
def data_is_private(_context: Context, data: str) -> None:
    CHECK.assertTrue((WORLD.beside(data) / ".git").is_dir())
    CHECK.assertEqual((WORLD.beside(data) / "quality/visibility.txt").read_text(), "private\n")


@then("{data}'s CLAUDE.md loads its README.md, AGENTS.md and app/README.md")
def data_loads_all(_context: Context, data: str) -> None:
    loaded = [line.removeprefix("@") for line in (WORLD.beside(data) / "CLAUDE.md").read_text().splitlines()]
    CHECK.assertEqual(loaded, ["README.md", "AGENTS.md", "app/README.md"])


def attribution_off(repo: Path) -> None:
    settings: dict[str, object] = json.loads((repo / ".claude/settings.json").read_text())
    CHECK.assertEqual(settings.get("attribution"), {"commit": "", "pr": "", "sessionUrl": False})


@then("it turns attribution off for agents")
def repo_attribution_off(_context: Context) -> None:
    attribution_off(WORLD.repo)


@then("{data} turns attribution off for agents")
def data_attribution_off(_context: Context, data: str) -> None:
    attribution_off(WORLD.beside(data))


@then("{data} lets agents reach itself from links in app")
def data_reaches_app(_context: Context, data: str) -> None:
    settings: dict[str, dict[str, list[str]]] = json.loads((WORLD.beside(data) / ".claude/settings.json").read_text())
    CHECK.assertEqual(settings["permissions"]["additionalDirectories"], [f"../../{data}"])


@then("{data} lists {term} as a private term")
def data_lists_a_term(_context: Context, data: str, term: str) -> None:
    CHECK.assertIn(term, (WORLD.beside(data) / "private-terms.txt").read_text().splitlines())


@then("app's private check reads {data}'s terms")
def app_reads_the_terms(_context: Context, data: str) -> None:
    CHECK.assertEqual(git(WORLD.beside("app"), "config", "private.terms").strip(), f"../{data}/private-terms.txt")


@then("{data}'s workflow checks out app inside it and runs scripts/public.sh there")
def data_workflow(_context: Context, data: str) -> None:
    workflow = (WORLD.beside(data) / ".github/workflows/public.yml").read_text()
    for line in (
        "repository: ${{ github.repository_owner }}/app\n",
        f"path: {data}/app\n",
        f"path: {data},",
        "run: scripts/public.sh\n",
        f"working-directory: {data}\n",
    ):
        CHECK.assertIn(line, workflow)


@when("app's README names {data}")
def readme_names_the_data_repo(_context: Context, data: str) -> None:
    with (WORLD.beside("app") / "README.md").open("a") as file:
        file.write(f"\nSee {data} for the rest.\n")


@when("app is a fresh clone with no link to its data repo, as on a CI runner")
def app_has_no_link(_context: Context) -> None:
    git(WORLD.beside("app"), "config", "--unset", "private.terms")


@when("{data} links its docs into app")
@when("{data} links its docs into app again")
def data_links(_context: Context, data: str) -> None:
    done = run(WORLD.beside(data), "scripts/link.sh")
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@when("{data} links only {listed} into app")
def data_links_only(_context: Context, data: str, listed: str) -> None:
    done = run(WORLD.beside(data), "scripts/link.sh", *paths(listed))
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@when("{data} unlinks its docs from app")
def data_unlinks(_context: Context, data: str) -> None:
    done = run(WORLD.beside(data), "scripts/link.sh", "--unlink")
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr
    CHECK.assertEqual(done.returncode, 0, WORLD.out)


@then("app's {listed} are {data}'s")
def app_has_the_data_files(_context: Context, listed: str, data: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    for path in paths(listed):
        CHECK.assertEqual((WORLD.beside("app") / path).resolve(), (WORLD.beside(data) / path).resolve(), path)


@then("app has nothing new to commit")
def app_has_nothing_new(_context: Context) -> None:
    CHECK.assertEqual(git(WORLD.beside("app"), "status", "--porcelain", "--untracked-files=all"), "")


@then("app has none of {listed}")
def app_has_none_of(_context: Context, listed: str) -> None:
    for path in paths(listed):
        CHECK.assertFalse(os.path.lexists(WORLD.beside("app") / path), path)


@then("{data} still has {listed}")
def data_still_has(_context: Context, data: str, listed: str) -> None:
    for path in paths(listed):
        CHECK.assertTrue((WORLD.beside(data) / path).is_file(), path)


@given("app has its own untracked AGENTS.md")
def app_has_its_own_rules(_context: Context) -> None:
    (WORLD.beside("app") / "AGENTS.md").write_text(OWN_RULES)


@then("app's AGENTS.md is still its own")
def app_keeps_its_own_rules(_context: Context) -> None:
    rules = WORLD.beside("app") / "AGENTS.md"
    CHECK.assertFalse(rules.is_symlink())
    CHECK.assertEqual(rules.read_text(), OWN_RULES)


@given("app has a commit and a tag by its owner, with their own email")
def a_commit_with_the_owners_email(_context: Context) -> None:
    email = f"alice@{OWN_DOMAIN}"
    env = ENV | {"GIT_AUTHOR_EMAIL": email, "GIT_COMMITTER_EMAIL": email}
    for command in (("commit", "-q", "--allow-empty", "-m", "Adding a note"), ("tag", "-a", "v0.1.0", "-m", "v0.1.0")):
        done = run(WORLD.beside("app"), "git", *command, env=env)
        CHECK.assertEqual(done.returncode, 0, done.stderr)
    CHECK.assertEqual(git(WORLD.beside("app"), "log", "-1", "--format=%ae %ce").split(), [email, email])


def commit_naming_a_home(app: Path, name: str) -> None:
    (app / f"{name}.md").write_text(f"Clone it into /home/{PERSON}/src.\n")
    git(app, "add", f"{name}.md")
    git(app, "commit", "-q", "-m", f"Adding {name}")


@given("app has a branch and a tag off the branch checked out, each naming a home directory")
def a_branch_and_a_tag_off_head(_context: Context) -> None:
    app = WORLD.beside("app")
    git(app, "switch", "-q", "-c", "notes")
    commit_naming_a_home(app, "on-branch")
    git(app, "switch", "-q", "--detach", "main")
    commit_naming_a_home(app, "on-tag")
    git(app, "tag", "-a", "v0.0.1", "-m", "v0.0.1")
    git(app, "switch", "-q", "main")
    CHECK.assertFalse((app / "on-branch.md").exists())


@when("app is cloned to {clone}, as the data repo's CI clones it")
def app_is_cloned(_context: Context, clone: str) -> None:
    git(WORLD.beside("app"), "clone", "-q", "--no-local", str(WORLD.beside("app")), str(WORLD.beside(clone)))
    CHECK.assertEqual(git(WORLD.beside(clone), "branch", "--format=%(refname:short)").split(), ["main"])


@given("app has a commit whose message holds a word no file holds")
def a_commit_with_a_word(_context: Context) -> None:
    git(WORLD.beside("app"), "commit", "-q", "--allow-empty", "-m", f"Adding the {HIDDEN_WORD} notes")


@when("app's private terms name that word")
def terms_name_the_word(_context: Context) -> None:
    terms = WORLD.beside("terms.txt")
    terms.write_text(f"{HIDDEN_WORD}\n")
    WORLD.env["PRIVATE_TERMS"] = str(terms)


@given("app tracks a .env file")
def app_tracks_an_env_file(_context: Context) -> None:
    (WORLD.beside("app") / ".env").write_text("TOKEN=planted\n")
    git(WORLD.beside("app"), "add", "-f", ".env")


@when("app says private in quality/visibility.txt")
def app_says_private(_context: Context) -> None:
    (WORLD.beside("app") / "quality/visibility.txt").write_text("private\n")


@when("GitHub shows app as public")
def github_shows_app_as_public(_context: Context) -> None:
    WORLD.env["REPO_VISIBILITY"] = "public"


@then("{script} fails in {where}, naming {text}")
def fails_in(_context: Context, script: str, where: str, text: str) -> None:
    done = run(WORLD.beside(where), script, env=ENV | WORLD.env)
    CHECK.assertNotEqual(done.returncode, 0, done.stdout)
    CHECK.assertIn(text, done.stdout + done.stderr)


@then("{script} in {where} does not name the owner's email")
def does_not_name_the_email(_context: Context, script: str, where: str) -> None:
    done = run(WORLD.beside(where), script, env=ENV | WORLD.env)
    out = done.stdout + done.stderr
    CHECK.assertIn(done.returncode, (0, 1), out)
    CHECK.assertNotIn("skip:", out)
    CHECK.assertNotIn(OWN_DOMAIN, out)


@then("{script} passes in {where}")
def passes_in(_context: Context, script: str, where: str) -> None:
    done = run(WORLD.beside(where), script, env=ENV | WORLD.env)
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)


def a_fake(tool: str, script: str) -> None:
    fakes = WORLD.beside("fakes")
    fakes.mkdir()
    (fakes / tool).write_text(script)
    (fakes / tool).chmod(0o755)
    WORLD.env.update({"PATH": f"{fakes}{os.pathsep}{ENV['PATH']}", "FAKE_LOG": str(WORLD.beside("calls.log"))})


def a_flaky(tool: str, fails: str, times: int) -> None:
    WORLD.start()
    a_fake(tool, FLAKY)
    WORLD.env.update({"FAKE_FAILS": fails, "FAKE_TIMES": str(times), "RETRY_WAITS": "0 0"})


def calls() -> list[str]:
    return Path(WORLD.env["FAKE_LOG"]).read_text().splitlines()


def pinned_channel() -> str:
    channel: str = tomllib.loads((WORLD.kit / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    return channel


@given("a copy of this repo whose rustup fails its first install")
def rustup_fails_once(_context: Context) -> None:
    a_flaky("rustup", "toolchain install", 1)


@given("a copy of this repo whose rustup first leaves the toolchain without cargo")
def rustup_leaves_no_cargo(_context: Context) -> None:
    a_flaky("rustup", "run", 1)


@given("a copy of this repo whose rustup always fails to install")
def rustup_always_fails(_context: Context) -> None:
    a_flaky("rustup", "toolchain install", 99)


@given("a copy of this repo with a Cargo.toml, whose advisory database fails to download once")
def advisory_database_fails_once(_context: Context) -> None:
    a_flaky("cargo", "audit update-db", 1)
    (WORLD.kit / "Cargo.toml").write_text("")


@when("{script} runs in the copy")
def runs_in_the_copy(_context: Context, script: str) -> None:
    done = run(WORLD.kit, script, env=ENV | WORLD.env)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@then("it passes, after removing the half-installed toolchain and installing it again")
def toolchain_installed_again(_context: Context) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    channel = pinned_channel()
    CHECK.assertEqual(
        calls(),
        ["toolchain install", f"toolchain uninstall {channel}", "toolchain install", f"run {channel} cargo --version"],
    )


@then("it passes, after finding no cargo, removing the toolchain and installing it again")
def toolchain_without_cargo_installed_again(_context: Context) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    channel = pinned_channel()
    check = f"run {channel} cargo --version"
    CHECK.assertEqual(
        calls(), ["toolchain install", check, f"toolchain uninstall {channel}", "toolchain install", check]
    )


@then("it fails after {count:d} installs")
def fails_after_installs(_context: Context, count: int) -> None:
    CHECK.assertNotEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual(sum(call == "toolchain install" for call in calls()), count, calls())


@then("it passes, after downloading the database again and auditing without a download")
def database_downloaded_again(_context: Context) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    made = calls()
    CHECK.assertEqual(made[:2], ["audit update-db", "audit update-db"])
    CHECK.assertTrue(made[2].startswith("audit --no-fetch "), made)


APPLICATION = ".local/share/applications/hash-gordon.desktop"
RUNNING: list[subprocess.Popen[bytes]] = []


@then("it is listed in the applications menu of {home}")
def listed_in_the_menu(_context: Context, home: str) -> None:
    CHECK.assertIn(b'hash-gordon-tray"\n', (WORLD.beside(home) / APPLICATION).read_bytes())


@then("it is not listed in the applications menu of {home}")
def not_listed_in_the_menu(_context: Context, home: str) -> None:
    CHECK.assertFalse((WORLD.beside(home) / APPLICATION).exists())


@then("it gives the whole path that starts it under {home}")
def gives_the_whole_path(_context: Context, home: str) -> None:
    CHECK.assertIn(str(WORLD.beside(home) / ".local/bin/hash-gordon-tray"), WORLD.out)


@given("a Snap Firefox under a home named {home}")
def a_snap_firefox(_context: Context, home: str) -> None:
    (WORLD.beside(home) / "snap/firefox").mkdir(parents=True)


@then("it warns that the browser cannot start the helper")
def warns_of_the_browser(_context: Context) -> None:
    CHECK.assertIn("cannot start the helper", WORLD.out)


@when("its tray is left running under {home}")
def left_running(_context: Context, home: str) -> None:
    # WHY: a program that only waits stands in for the tray, run from where the tray is installed
    tray = WORLD.beside(home) / ".local/share/hash-gordon/app/hash-gordon-tray"
    shutil.copy(str(shutil.which("sleep")), tray)
    RUNNING[:] = [subprocess.Popen([tray, "60"])]


@then("the tray left running has stopped")
def has_stopped(_context: Context) -> None:
    CHECK.assertIsNotNone(RUNNING[0].wait(timeout=10))


@given("a copy of this repo with an update taken from pull request {number} on {branch}")
def an_update_taken(_context: Context, number: str, branch: str) -> None:
    WORLD.start()
    remote = WORLD.beside("remote.git")
    git(WORLD.kit, "init", "-q", "--bare", "-b", "main", str(remote))
    git(WORLD.kit, "remote", "add", "origin", str(remote))
    git(WORLD.kit, "push", "-q", "origin", "main")
    base = git(WORLD.kit, "rev-parse", "HEAD").strip()
    (WORLD.kit / "Cargo.lock").write_text("version = 4\n")
    git(WORLD.kit, "add", "Cargo.lock")
    git(WORLD.kit, "commit", "-q", "-m", "Updating serde to 1.0.300")
    tree = git(WORLD.kit, "rev-parse", "HEAD^{tree}").strip()
    patch = subprocess.run(
        ["git", "format-patch", "--stdout", f"{base}..HEAD"],
        cwd=WORLD.kit,
        env=ENV,
        check=True,
        capture_output=True,
        timeout=TIMEOUT,
    ).stdout
    git(WORLD.kit, "reset", "-q", "--hard", base)
    a_fake("gh", FAKE_DEPENDABOT)
    WORLD.env.update(
        {
            "FAKE_BRANCH": branch,
            "PATCH": base64.b64encode(gzip.compress(patch, mtime=0)).decode(),
            "GH_TOKEN": "token",
            "BASE": base,
            "TREE": tree,
            "TAKEN": number,
        }
    )


@given("{branch} is already deleted")
def branch_already_deleted(_context: Context, branch: str) -> None:
    CHECK.assertEqual(WORLD.env["FAKE_BRANCH"], branch)
    WORLD.env["FAKE_GONE"] = "1"


@when("{script} lands it")
def lands_it(_context: Context, script: str) -> None:
    done = run(WORLD.kit, script, WORLD.env["BASE"], WORLD.env["TREE"], WORLD.env["TAKEN"], env=ENV | WORLD.env)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@then("the default branch has the update")
def default_branch_has_the_update(_context: Context) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual(git(WORLD.beside("remote.git"), "rev-parse", "main^{tree}").strip(), WORLD.env["TREE"])


@then("pull request {number} is closed and {branch} is deleted")
def closed_and_deleted(_context: Context, number: str, branch: str) -> None:
    made = calls()
    CHECK.assertIn(f"api -X PATCH repos/{{owner}}/{{repo}}/pulls/{number} -f state=closed --silent", made)
    CHECK.assertIn(f"api -X DELETE repos/{{owner}}/{{repo}}/git/refs/heads/{branch} --silent", made)


@then("it says {branch} is left to delete by hand")
def says_left_by_hand(_context: Context, branch: str) -> None:
    CHECK.assertIn(f"{branch} is left to delete by hand", WORLD.out)


@then("CI is started on the default branch")
def ci_started(_context: Context) -> None:
    CHECK.assertIn("api -X POST repos/{owner}/{repo}/actions/workflows/ci.yml/dispatches -f ref=main", calls())


FAKE_PULLS = """#!/usr/bin/env bash
repo=$(basename "$PWD")
printf '%s %s\\n' "$repo" "$*" >> "$FAKE_LOG"
pull="$FAKE_PULLS_DIR/$repo"
case "$*" in
    *"pulls?head="*) [ ! -f "$pull" ] || echo "7 $(cat "$pull") $(git rev-parse HEAD)" ;;
    "api -X PUT "*)
        if [ -f "$pull.refused" ]; then echo "merge refused" >&2; exit 1; fi
        git push -q origin HEAD:main
        echo "closed true" > "$pull" ;;
    *"-f title="*) echo "open false" > "$pull"; echo "https://example.com/$repo/pull/7" ;;
    *"/pulls/7 "*) echo "$(cat "$pull.checks" 2> /dev/null || echo clean) Adding a note" ;;
esac
"""
CODE = "app"
NOTES = "notes.cfg"
DOCS = f"{CODE}-data"
PAIR = (CODE, DOCS)


def remote(repo: str) -> Path:
    return WORLD.beside(f"remotes/{repo}.git")


def taken_and_pushed() -> None:
    app = an_app()
    WORLD.adopt(".", where=app)
    for repo in PAIR:
        where = WORLD.beside(repo)
        (where / NOTES).write_text("kept = 1\n")
    (app / "quality/visibility.txt").unlink(missing_ok=True)
    push_both()


def push_both() -> None:
    for repo in PAIR:
        where = WORLD.beside(repo)
        remote(repo).mkdir(parents=True)
        git(remote(repo), "init", "-q", "--bare", "-b", "main")
        git(where, "add", "-A")
        git(where, "commit", "-q", "-m", "Taking the kit")
        git(where, "branch", "-M", "main")
        git(where, "remote", "add", "origin", str(remote(repo)))
        git(where, "push", "-q", "-u", "origin", "main")


def nest() -> None:
    both("--yes", "clone")
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)


def stubbed() -> None:
    app = an_app()
    WORLD.adopt(".", where=app)
    (app / "scripts/commit.sh").write_text(
        '#!/usr/bin/env bash\n# usage: commit.sh m\nset -euo pipefail\ngit add -u\ngit commit -q -m "$1"\n'
    )
    (app / "scripts/push.sh").write_text(
        "#!/usr/bin/env bash\n# usage: push.sh\nset -euo pipefail\ngit push -q -u origin HEAD\n"
    )
    for repo in PAIR:
        (WORLD.beside(repo) / NOTES).write_text("kept = 1\n")
    push_both()
    a_fake("gh", FAKE_PULLS)
    WORLD.beside("pulls").mkdir()
    WORLD.env["FAKE_PULLS_DIR"] = str(WORLD.beside("pulls"))


@given("app and {data}, pushed to their remotes side by side")
def a_pair_side_by_side(_context: Context, data: str) -> None:
    CHECK.assertEqual(data, DOCS)
    stubbed()


@given("app and {data} with their remotes, app a submodule of {holder}")
def a_pair_with_remotes(_context: Context, data: str, holder: str = DOCS) -> None:
    CHECK.assertEqual((data, holder), (DOCS, DOCS))
    stubbed()
    nest()


def both(*args: str, answer: str = "") -> None:
    done = subprocess.run(
        runnable(("scripts/both.sh", *args)),
        cwd=WORLD.beside(DOCS),
        env=ENV | WORLD.env,
        input=answer,
        check=False,
        capture_output=True,
        text=True,
        timeout=TIMEOUT,
    )
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@when("both.sh runs {line} and the answer is {answer}")
def both_runs_with_an_answer(_context: Context, line: str, answer: str) -> None:
    both(*shlex.split(line), answer=f"{answer}\n")


@when("both.sh runs {line}")
def both_runs(_context: Context, line: str) -> None:
    both(*shlex.split(line))


@when("GitHub accepts it and both.sh runs {line}")
def github_accepts(_context: Context, line: str) -> None:
    (WORLD.beside("pulls") / f"{DOCS}.refused").unlink()
    both(*shlex.split(line))
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)


def current(repo: str) -> str:
    return git(WORLD.beside(repo), "branch", "--show-current").strip()


@then("app and {data} are on {branch}")
def both_are_on(_context: Context, data: str, branch: str) -> None:
    CHECK.assertEqual(data, DOCS)
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual([current(repo) for repo in PAIR], [branch, branch])


@then("both.sh says {text}")
def both_says(_context: Context, text: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertIn(text, WORLD.out)


@given("{repo} is on a branch named {branch}")
def a_repo_is_elsewhere(_context: Context, repo: str, branch: str) -> None:
    git(WORLD.beside(repo), "switch", "-q", "-c", branch)


@then("{repo} is still on {branch}")
def a_repo_stayed(_context: Context, repo: str, branch: str) -> None:
    CHECK.assertEqual(current(repo), branch)


@then("app is a submodule of {data} on {branch} that reads its private terms")
def app_is_a_submodule(_context: Context, data: str, branch: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    app = WORLD.beside("app")
    CHECK.assertEqual(app.parent, WORLD.beside(data))
    CHECK.assertEqual(current("app"), branch)
    CHECK.assertEqual((app / NOTES).read_text(), "kept = 1\n")
    CHECK.assertEqual(git(app, "config", "private.terms").strip(), "../private-terms.txt")


@then("{data}'s remote names app as {url}")
def data_names_the_code(_context: Context, data: str, url: str) -> None:
    modules = git(remote(data), "show", "main:.gitmodules")
    CHECK.assertIn(f"url = {url}\n", modules)


@given("{data} is cloned again with its submodules")
def data_is_cloned_again(_context: Context, data: str) -> None:
    where = WORLD.beside(data)
    where.rename(WORLD.beside(f"{data}-first"))
    git(WORLD.beside("remotes"), "clone", "-q", "--recurse-submodules", str(remote(data)), str(where))


@given("app is on no branch, as after git submodule update")
def app_is_detached(_context: Context) -> None:
    git(WORLD.beside("app"), "switch", "-q", "--detach")


def on_a_branch(branch: str) -> None:
    for repo in PAIR:
        git(WORLD.beside(repo), "switch", "-q", "-c", branch)


@given("app and {data}, both on the branch {branch}")
def a_pair_on_a_branch(context: Context, data: str, branch: str) -> None:
    a_pair_with_remotes(context, data)
    on_a_branch(branch)


def commit_on(repo: str) -> None:
    where = WORLD.beside(repo)
    (where / "note.cfg").write_text("A note.\n")
    git(where, "add", "note.cfg")
    git(where, "commit", "-q", "-m", "Adding a file")


@given("app and {data}, each with a commit on {branch}")
def a_pair_with_commits(context: Context, data: str, branch: str) -> None:
    a_pair_on_a_branch(context, data, branch)
    for repo in PAIR:
        commit_on(repo)


@given("{repo} has a commit pushed on {branch}")
def a_pushed_commit(_context: Context, repo: str, branch: str) -> None:
    commit_on(repo)
    git(WORLD.beside(repo), "push", "-q", "-u", "origin", branch)


@given("app and {data}, each with a pull request from {branch}")
def a_pair_with_pulls(context: Context, data: str, branch: str) -> None:
    a_pair_on_a_branch(context, data, branch)
    for repo in PAIR:
        a_pushed_commit(context, repo, branch)
        (WORLD.beside("pulls") / repo).write_text("open false\n")


@given("{repo} has a changed file")
def a_changed_file(_context: Context, repo: str) -> None:
    with (WORLD.beside(repo) / NOTES).open("a") as file:
        file.write("more = 2\n")


@given("{repo} has a file nobody added")
def a_stray_file(_context: Context, repo: str) -> None:
    (WORLD.beside(repo) / "stray.txt").write_text("stray\n")


def last_subject(repo: str) -> str:
    return git(WORLD.beside(repo), "log", "-1", "--format=%s").strip()


@then('{repo}\'s last commit is "{subject}"')
def a_repo_committed(_context: Context, repo: str, subject: str) -> None:
    CHECK.assertEqual(last_subject(repo), subject, WORLD.out)


@then('{repo}\'s last commit is not "{subject}"')
def a_repo_did_not_commit(_context: Context, repo: str, subject: str) -> None:
    CHECK.assertNotEqual(last_subject(repo), subject, WORLD.out)


def has_branch(repo: str, branch: str) -> bool:
    return bool(git(remote(repo), "branch", "--list", branch).strip())


@then("neither remote has the branch {branch}")
def neither_has(_context: Context, branch: str) -> None:
    CHECK.assertEqual([has_branch(repo, branch) for repo in PAIR], [False, False])


@then("both remotes have the branch {branch}")
def both_have(_context: Context, branch: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual([has_branch(repo, branch) for repo in PAIR], [True, True])


@then("app's remote has the branch {branch}")
def app_remote_has(_context: Context, branch: str) -> None:
    CHECK.assertTrue(has_branch("app", branch), WORLD.out)


@given("{repo}'s remote refuses pushes")
def a_remote_refuses(_context: Context, repo: str) -> None:
    hook = remote(repo) / "hooks/pre-receive"
    hook.write_text("#!/bin/sh\nexit 1\n")
    hook.chmod(0o755)


def pull_calls(part: str) -> list[str]:
    log = Path(WORLD.env["FAKE_LOG"])
    return [call for call in (log.read_text().splitlines() if log.exists() else []) if part in call]


@then("a pull request is opened in {data} and none in app")
def opened_in_data_only(_context: Context, data: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual([call.split()[0] for call in pull_calls("-f title=")], [data], WORLD.out)


@then("no pull request is opened")
def none_opened(_context: Context) -> None:
    CHECK.assertEqual(pull_calls("-f title="), [])


@given("{data}'s pull request has failing checks")
def failing_checks(_context: Context, data: str) -> None:
    (WORLD.beside("pulls") / f"{data}.checks").write_text("unstable\n")


@then("no pull request is merged")
def none_merged(_context: Context) -> None:
    CHECK.assertEqual(pull_calls("api -X PUT"), [])


@given("GitHub refuses to merge {data}'s pull request")
def github_refuses(_context: Context, data: str) -> None:
    (WORLD.beside("pulls") / f"{data}.refused").write_text("")


@then("both pull requests are squash merged, app's once")
def both_merged(_context: Context) -> None:
    merges = pull_calls("api -X PUT")
    CHECK.assertEqual([call.split()[0] for call in merges], [CODE, DOCS, DOCS], merges)
    CHECK.assertTrue(all("merge_method=squash" in call for call in merges), merges)


@given("{repo} is switched back to {branch}")
def a_repo_switched_back(_context: Context, repo: str, branch: str) -> None:
    git(WORLD.beside(repo), "switch", "-q", branch)


@then("{data} still records the code commit it did")
def data_records_the_same(_context: Context, data: str) -> None:
    recorded = git(WORLD.beside(data), "rev-parse", "HEAD:app")
    CHECK.assertEqual(recorded, git(WORLD.beside(data), "rev-parse", "HEAD~1:app"), WORLD.out)


@then("{data}'s remote records app's remote main")
def data_records_main(_context: Context, data: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertEqual(git(remote(data), "rev-parse", "main:app"), git(remote("app"), "rev-parse", "main"), WORLD.out)


@given("{data}'s remote refuses the record")
def the_record_is_refused(_context: Context, data: str) -> None:
    hook = remote(data) / "hooks/pre-receive"
    hook.write_text("#!/bin/sh\nread old new ref\n! git log -1 --format=%s $new | grep -q Recording\n")
    hook.chmod(0o755)


@when("{data}'s remote accepts it again")
def the_record_is_accepted(_context: Context, data: str) -> None:
    (remote(data) / "hooks/pre-receive").unlink()


@then("{data} holds no second data repo")
def no_second_data_repo(_context: Context, data: str) -> None:
    CHECK.assertFalse((WORLD.beside(data) / data).exists())
    CHECK.assertTrue((WORLD.beside(data) / "AGENTS.md").is_file())


@given("a copy of this repo with a workspace of one crate and its tests")
def a_tested_workspace(context: Context) -> None:
    copy_with_a_change(context)
    crate = WORLD.kit / "crates/planted"
    (crate / "src").mkdir(parents=True)
    (WORLD.kit / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/planted"]\nresolver = "3"\n')
    (crate / "Cargo.toml").write_text('[package]\nname = "planted"\nversion = "0.1.0"\nedition = "2024"\n')
    (crate / "src/lib.rs").write_text("#[cfg(test)]\nmod tests;\n")
    (crate / "src/tests.rs").write_text("#[test]\nfn always() {}\n")
    (WORLD.kit / "quality/mutants.txt").write_text("")
    done = run(WORLD.kit, "cargo", "generate-lockfile", "--offline")
    CHECK.assertEqual(done.returncode, 0, done.stdout + done.stderr)
    git(WORLD.kit, "add", "-A")
    git(WORLD.kit, "commit", "-q", "-m", "Adding a crate")


@when("the copy changes {path}")
def the_copy_changes(_context: Context, path: str) -> None:
    with (WORLD.kit / path).open("a") as file:
        file.write("\n")


@when("the copy gains a test in crates/planted that only a debug build runs")
def the_copy_gains_a_debug_test(_context: Context) -> None:
    with (WORLD.kit / "crates/planted/src/tests.rs").open("a") as file:
        file.write("\n#[cfg(debug_assertions)]\n#[test]\nfn only_in_debug() {}\n")


@when('the copy runs "{command}"')
@then('the copy runs "{command}"')
def the_copy_runs(_context: Context, command: str) -> None:
    done = run(WORLD.kit, *command.split())
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@then("it passes, saying {text}")
def it_passes_saying(_context: Context, text: str) -> None:
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)
    CHECK.assertIn(text, WORLD.out)


NIGHT_GH = """#!/usr/bin/env bash
printf '%s\\n' "$*" >> "$FAKE_LOG"
case "$*" in
    *"/runs?"*) echo "$FAKE_GREEN" ;;
    *"/issues?"*) echo "$FAKE_ISSUE" ;;
esac
"""


def a_night(context: Context) -> None:
    copy_with_a_change(context)
    fake = WORLD.kit.parent / "fake"
    fake.mkdir()
    (fake / "gh").write_text(NIGHT_GH)
    (fake / "gh").chmod(0o755)
    WORLD.env.update(PATH=f"{fake}{os.pathsep}{ENV['PATH']}", FAKE_LOG=str(fake / "log"), FAKE_GREEN="", FAKE_ISSUE="")


@when("the copy stages a new file, notes.toml")
def the_copy_stages_toml(_context: Context) -> None:
    (WORLD.kit / "notes.toml").write_text("count = 1\n")
    git(WORLD.kit, "add", "notes.toml")


@then("the output does not say {text}")
def the_output_does_not_say(_context: Context, text: str) -> None:
    CHECK.assertNotIn(text, WORLD.out)


@given("a copy of this repo, whose last green nightly ran its newest commit")
def a_night_already_green(context: Context) -> None:
    a_night(context)
    WORLD.env["FAKE_GREEN"] = git(WORLD.kit, "rev-parse", "HEAD").strip()


def night_script(script: str, **extra: str) -> None:
    done = run(WORLD.kit, *script.split(), env=ENV | WORLD.env | extra)
    WORLD.code, WORLD.out = done.returncode, done.stdout + done.stderr


@when("the copy asks on a {day} whether the nightly run is due")
def ask_whether_due(_context: Context, day: str) -> None:
    night_script("scripts/nightly-due.sh", EVENT="schedule", WEEKDAY={"Monday": "1", "Tuesday": "2"}[day])


@given("a copy of this repo, with a GitHub that has no open issue")
def a_github_without_the_issue(context: Context) -> None:
    a_night(context)


@given("its GitHub now has that issue open")
def the_issue_is_open(_context: Context) -> None:
    WORLD.env["FAKE_ISSUE"] = "7"


@when("the copy reports a failed night")
def report_a_failed_night(_context: Context) -> None:
    night_script("scripts/nightly-failed.sh", RUN_URL="https://example.com/run/1")
    CHECK.assertEqual(WORLD.code, 0, WORLD.out)


@then("its GitHub was asked to open an issue titled {title}")
def asked_to_open(_context: Context, title: str) -> None:
    CHECK.assertIn(f"api -X POST repos/{{owner}}/{{repo}}/issues -f title={title}", "\n".join(calls()))


@then("its GitHub was asked to comment on it")
def asked_to_comment(_context: Context) -> None:
    CHECK.assertIn("api -X POST repos/{owner}/{repo}/issues/7/comments", calls()[-1])


@when("the copy gains a function in crates/planted that no test pins")
def the_copy_gains_an_unpinned_function(_context: Context) -> None:
    with (WORLD.kit / "crates/planted/src/lib.rs").open("a") as file:
        file.write("\npub fn double(count: u32) -> u32 {\n    count * 2\n}\n")


@when("the copy holds the crate planted in quality/mutants.txt")
def the_copy_holds_the_crate(_context: Context) -> None:
    with (WORLD.kit / "quality/mutants.txt").open("a") as file:
        file.write("planted\n")


@given("a copy of this repo, whose newest commit no nightly has passed")
def a_release_without_a_nightly(context: Context) -> None:
    a_night(context)


@when("a nightly run passes on its newest commit")
def a_nightly_passes(_context: Context) -> None:
    WORLD.env["FAKE_GREEN"] = "https://example.com/run/2"


@when("the copy asks whether its newest commit may be released")
@then("the copy asks whether its newest commit may be released")
def ask_whether_releasable(_context: Context) -> None:
    sha = git(WORLD.kit, "rev-parse", "HEAD").strip()
    night_script(f"scripts/release-gate.sh {sha}")
    CHECK.assertIn(f"head_sha={sha}", calls()[-1])


@when("the copy asks the same, naming the tag {tag} to run on")
def ask_with_a_tag(_context: Context, tag: str) -> None:
    night_script(f"scripts/release-gate.sh HEAD {tag}")


@then("its GitHub was asked to run ci.yml on {tag}")
def asked_to_run(_context: Context, tag: str) -> None:
    CHECK.assertIn(f"workflow run ci.yml --ref {tag}", calls())
