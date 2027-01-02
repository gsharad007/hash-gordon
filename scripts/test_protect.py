import json
import subprocess
import tempfile
import unittest
from collections.abc import Sequence
from pathlib import Path

from protect import PLAN, RULESET, apply, missing, payload

ROOT = Path(__file__).resolve().parent.parent
CI = "name: ci\non:\n  push:\njobs:\n  pr:\n    runs-on: ubuntu-24.04\n  fast:\n    runs-on: ubuntu-24.04\n"


def ruleset(*checks: str) -> str:
    rules: list[dict[str, object]] = [{"type": "deletion"}]
    if checks:
        parameters = {"required_status_checks": [{"context": check} for check in checks]}
        rules.append({"type": "required_status_checks", "parameters": parameters})
    return json.dumps({"name": "main", "rules": rules})


class Gh:
    def __init__(self, listed: object, *, fails: str = "") -> None:
        self.calls: list[tuple[tuple[str, ...], str]] = []
        self.listed = listed
        self.fails = fails

    def __call__(self, args: Sequence[str], stdin: str) -> subprocess.CompletedProcess[str]:
        self.calls.append((tuple(args), stdin))
        out = json.dumps(self.listed) if len(self.calls) == 1 else "{}"
        return subprocess.CompletedProcess(list(args), 1 if self.fails else 0, out, self.fails)


class Folder(unittest.TestCase):
    def setUp(self) -> None:
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.folder = Path(scratch.name)

    def write(self, name: str, text: str) -> None:
        place = self.folder / name
        place.parent.mkdir(parents=True, exist_ok=True)
        place.write_text(text)


class Apply(Folder):
    def test_creates_a_ruleset_the_repo_lacks(self) -> None:
        self.write(RULESET, ruleset())
        gh = Gh([{"id": 4, "name": "other"}])
        self.assertIn("created", apply(self.folder, gh))
        args, stdin = gh.calls[1]
        self.assertEqual(args[:3], ("--method", "POST", "repos/{owner}/{repo}/rulesets"))
        self.assertEqual(json.loads(stdin)["name"], "main")

    def test_updates_the_ruleset_of_the_same_name(self) -> None:
        self.write(RULESET, ruleset())
        gh = Gh([{"id": 7, "name": "main"}])
        self.assertIn("updated", apply(self.folder, gh))
        self.assertEqual(gh.calls[1][0][:3], ("--method", "PUT", "repos/{owner}/{repo}/rulesets/7"))

    def test_says_what_the_plan_does_not_offer(self) -> None:
        self.write(RULESET, ruleset())
        gh = Gh([], fails="gh: Upgrade to GitHub Pro or make this repository public (HTTP 403)")
        with self.assertRaisesRegex(ValueError, PLAN):
            apply(self.folder, gh)

    def test_passes_on_any_other_refusal(self) -> None:
        self.write(RULESET, ruleset())
        with self.assertRaisesRegex(ValueError, "HTTP 404"):
            apply(self.folder, Gh([], fails="gh: Not Found (HTTP 404)"))

    def test_a_repo_without_a_ruleset_is_refused(self) -> None:
        with self.assertRaisesRegex(ValueError, "no quality/ruleset.json"):
            payload(self.folder)


class Missing(Folder):
    def test_a_check_no_job_reports_is_named(self) -> None:
        self.write(".github/workflows/ci.yml", CI)
        self.write(RULESET, ruleset("pr", "gone", "runs-on", "push"))
        self.assertEqual(missing(self.folder), ["gone", "runs-on", "push"])

    def test_an_empty_list_of_checks_is_refused(self) -> None:
        self.write(RULESET, json.dumps({"rules": [{"type": "required_status_checks", "parameters": {}}]}))
        with self.assertRaisesRegex(ValueError, "no check"):
            missing(self.folder)


class Kit(unittest.TestCase):
    def types(self, folder: Path) -> set[str]:
        return {rule["type"] for rule in json.loads(payload(folder))["rules"]}

    def test_a_code_repo_takes_only_pull_requests_whose_checks_passed(self) -> None:
        wanted = {"deletion", "non_fast_forward", "pull_request", "required_status_checks"}
        self.assertEqual(self.types(ROOT), wanted)
        self.assertEqual(missing(ROOT), [])

    @unittest.skipUnless((ROOT / "quality/templates/data").is_dir(), "the data templates are not taken here")
    def test_a_data_repo_keeps_direct_pushes(self) -> None:
        self.assertEqual(self.types(ROOT / "quality/templates/data"), {"deletion", "non_fast_forward"})


if __name__ == "__main__":
    unittest.main()
