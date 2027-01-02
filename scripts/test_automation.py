import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUNS_ON_EVERY_READY_PULL_REQUEST = (
    "${{ !cancelled() && needs.due.outputs.due != 'no'",
    "!github.event.pull_request.draft",
)


def job(name: str) -> str:
    workflow = (ROOT / ".github/workflows/ci.yml").read_text()
    found = re.search(rf"^  {name}:\n((?:    .*\n)+)", workflow, re.MULTILINE)
    return found.group(1) if found else ""


class Automation(unittest.TestCase):
    def test_a_forks_pull_request_runs_the_required_checks(self) -> None:
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        self.assertIn("\n  pull_request:\n", workflow)
        due, draft = RUNS_ON_EVERY_READY_PULL_REQUEST
        for name in ("fast", "full", "windows", "browser"):
            condition = next(line for line in job(name).splitlines() if line.startswith("    if: "))
            self.assertIn(due, condition, name)
            self.assertNotIn("head.repo", condition, name)
            if name != "fast":
                self.assertIn(draft, condition, name)

    def test_windows_packages_a_release_before_one_is_tagged(self) -> None:
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        windows = workflow.split("\n  windows:\n")[1].split("\n  browser:\n")[0]
        self.assertIn("run: scripts/build-release.sh ci windows .exe", windows)

    def test_every_cargo_lockfile_is_watched_for_updates(self) -> None:
        watched = (ROOT / ".github/dependabot.yml").read_text()
        for place in ("/", "/fuzz"):
            self.assertIn(f"- package-ecosystem: cargo\n    directory: {place}\n", watched)


if __name__ == "__main__":
    unittest.main()
