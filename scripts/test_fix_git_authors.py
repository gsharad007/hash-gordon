import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TIMEOUT = 120

SCRIPT = Path(__file__).with_name("fix_git_authors.py").resolve()
DEV = "dev <dev@example.com>"
OWNER = "owner <owner@example.com>"
ROLES = ("GIT_AUTHOR", "GIT_COMMITTER")


def as_people(author: str, committer: str) -> dict[str, str]:
    env = os.environ | {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
    for role, identity in zip(ROLES, (author, committer), strict=True):
        name, email = identity.removesuffix(">").split(" <")
        env |= {f"{role}_NAME": name, f"{role}_EMAIL": email}
    return env


class FixAuthors(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        root = Path(self.scratch.name)
        self.repo = root / "test checkout"
        self.repo.mkdir()
        self.origin = (root / "remote.git").as_posix()
        self.config = root / "test config.json"
        self.git("init", "-q", "--bare", self.origin)
        self.git("init", "-q", "-b", "main")
        self.git("remote", "add", "origin", self.origin)
        (self.repo / "data").write_bytes(b"unchanged")
        self.git("add", "data")
        self.git("commit", "-q", "-m", "Adding data")
        self.git("tag", "v1")
        self.git("push", "-q", "origin", "main", "refs/tags/v1")

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def git(self, *args: str, author: str = DEV, committer: str = DEV) -> str:
        env = as_people(author, committer)
        return subprocess.run(
            ["git", *args], cwd=self.repo, env=env, check=True, capture_output=True, text=True, timeout=TIMEOUT
        ).stdout.strip()

    def fix(self, *args: str, people: dict[str, str]) -> subprocess.CompletedProcess[str]:
        self.config.write_text(json.dumps({"origin": self.origin, "map": people, "keep": []}), encoding="utf-8")
        command = [sys.executable, str(SCRIPT), "--config", str(self.config), *args]
        return subprocess.run(
            command,
            cwd=self.repo,
            env=as_people(DEV, DEV),
            check=False,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
        )

    def test_a_preview_changes_nothing(self) -> None:
        before = self.git("rev-parse", "HEAD")
        self.assertEqual(self.fix(people={DEV: OWNER}).returncode, 0)
        self.assertEqual(self.git("rev-parse", "HEAD"), before)
        self.assertIn(before, self.git("ls-remote", "origin", "refs/heads/main"))

    def test_apply_maps_the_author_here_and_on_origin(self) -> None:
        tree = self.git("rev-parse", "HEAD^{tree}")
        self.assertEqual(self.fix("--apply", people={DEV: OWNER}).returncode, 0)
        self.assertEqual(self.git("log", "-1", "--format=%an <%ae>"), OWNER)
        self.assertEqual(self.git("rev-parse", "HEAD^{tree}"), tree)
        after = self.git("rev-parse", "HEAD")
        for ref in ("refs/heads/main", "refs/tags/v1"):
            self.assertEqual(self.git("ls-remote", "origin", ref).split()[0], after)
        self.assertTrue(list((self.repo / ".git").glob("before-authors-*.bundle")))

    def test_a_commit_whose_only_stranger_is_its_committer_is_rewritten(self) -> None:
        self.git("commit", "-q", "--allow-empty", "-m", "Adding a note", author=OWNER)
        self.assertEqual(self.fix("--apply", people={DEV: OWNER}).returncode, 0)
        people = self.git("log", "--format=%an <%ae>%n%cn <%ce>").splitlines()
        self.assertEqual(set(people), {OWNER})

    def test_an_identity_that_is_not_a_name_and_email_is_refused(self) -> None:
        before = self.git("rev-parse", "HEAD")
        done = self.fix("--apply", people={DEV: "owner <owner@example.com"})
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("owner <owner@example.com is not Name <email>", done.stderr)
        self.assertEqual(self.git("rev-parse", "HEAD"), before)


if __name__ == "__main__":
    unittest.main()
