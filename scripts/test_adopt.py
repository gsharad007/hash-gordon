import unittest
from pathlib import Path

from adopt import (
    ADDED,
    COPY,
    DELETE,
    KEPT,
    KEPT_OUT,
    LEAVE,
    MOVED,
    PORTED,
    REMOVED,
    STRANDED,
    UPDATED,
    YOURS,
    Record,
    Step,
    beside_problem,
    data_dir,
    docs_beside,
    filled,
    parse_record,
    plan,
    record_text,
    seeds,
    split,
    taken,
)

KIT = {"a.sh": "k1", "docs/b.md": "k2", "docs/c.md": "k3"}
NONE: frozenset[str] = frozenset()


def one(
    kit: dict[str, str],
    record: dict[str, str],
    here: dict[str, str],
    named: frozenset[str] = NONE,
    away: frozenset[str] = NONE,
) -> Step:
    [step] = plan(kit, record, here, named, away)
    return step


class NewFiles(unittest.TestCase):
    def test_a_kit_file_missing_here_is_copied_and_recorded(self) -> None:
        self.assertEqual(one({"a": "k"}, {}, {}), Step("a", COPY, "k", ADDED))

    def test_a_file_already_equal_to_the_kit_is_only_recorded(self) -> None:
        self.assertEqual(one({"a": "k"}, {}, {"a": "k"}), Step("a", LEAVE, "k", ""))

    def test_a_different_file_never_adopted_is_left_alone_and_not_recorded(self) -> None:
        self.assertEqual(one({"a": "k"}, {}, {"a": "h"}), Step("a", LEAVE, None, YOURS))


class AdoptedFiles(unittest.TestCase):
    def test_an_untouched_file_the_kit_changed_is_updated(self) -> None:
        self.assertEqual(one({"a": "k2"}, {"a": "k1"}, {"a": "k1"}), Step("a", COPY, "k2", UPDATED))

    def test_an_untouched_file_the_kit_kept_is_left_quietly(self) -> None:
        self.assertEqual(one({"a": "k"}, {"a": "k"}, {"a": "k"}), Step("a", LEAVE, "k", ""))

    def test_a_ported_file_is_never_overwritten(self) -> None:
        self.assertEqual(one({"a": "k"}, {"a": "k"}, {"a": "h"}), Step("a", LEAVE, "k", ""))

    def test_a_ported_file_the_kit_changed_is_reported_once(self) -> None:
        self.assertEqual(one({"a": "k2"}, {"a": "k1"}, {"a": "h"}), Step("a", LEAVE, "k2", PORTED))

    def test_a_ported_file_that_now_equals_the_kit_is_current(self) -> None:
        self.assertEqual(one({"a": "k2"}, {"a": "k1"}, {"a": "k2"}), Step("a", LEAVE, "k2", ""))

    def test_a_file_deleted_here_stays_out(self) -> None:
        self.assertEqual(one({"a": "k"}, {"a": "k"}, {}), Step("a", LEAVE, "k", ""))

    def test_a_file_deleted_here_that_the_kit_changed_is_mentioned(self) -> None:
        self.assertEqual(one({"a": "k2"}, {"a": "k1"}, {}), Step("a", LEAVE, "k2", KEPT_OUT))

    def test_naming_a_deleted_file_brings_it_back(self) -> None:
        self.assertEqual(one({"a": "k"}, {"a": "k"}, {}, frozenset({"a"})), Step("a", COPY, "k", ADDED))


class FilesGoneFromTheKit(unittest.TestCase):
    def test_an_untouched_file_is_removed(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {"a": "k"}), Step("a", DELETE, None, REMOVED))

    def test_a_changed_file_is_kept_and_forgotten(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {"a": "h"}), Step("a", LEAVE, None, KEPT))

    def test_a_file_already_deleted_here_is_forgotten(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {}), Step("a", LEAVE, None, ""))


class Taken(unittest.TestCase):
    def test_a_dot_takes_the_whole_kit(self) -> None:
        self.assertEqual(taken(KIT, (".",)), KIT)

    def test_a_folder_takes_the_files_under_it(self) -> None:
        self.assertEqual(taken(KIT, ("docs",)), {"docs/b.md": "k2", "docs/c.md": "k3"})

    def test_a_trailing_slash_is_the_same_folder(self) -> None:
        self.assertEqual(taken(KIT, ("docs/",)), taken(KIT, ("docs",)))

    def test_a_file_takes_itself_and_no_file_that_only_starts_like_it(self) -> None:
        self.assertEqual(taken({"a.sh": "k1", "a.sh.bak": "k9"}, ("a.sh",)), {"a.sh": "k1"})

    def test_a_path_not_in_the_kit_is_refused(self) -> None:
        with self.assertRaisesRegex(ValueError, "nope: not in the kit"):
            taken(KIT, ("nope",))


class Records(unittest.TestCase):
    def test_a_record_reads_back_as_written(self) -> None:
        record = Record("c0ffee", "v1.2.0", (".",), {"b": "k2", "a": "k1"})
        self.assertEqual(parse_record(record_text(record)), record)

    def test_a_record_is_sorted_and_tab_separated(self) -> None:
        text = record_text(Record("c0ffee", "v1.2.0", ("docs", "a.sh"), {"b": "k2", "a": "k1"}))
        self.assertEqual(text, "from\tc0ffee\tv1.2.0\ntake\ta.sh\ntake\tdocs\nfile\tk1\ta\nfile\tk2\tb\n")

    def test_no_record_is_an_empty_one(self) -> None:
        self.assertEqual(parse_record(""), Record("", "", (), {}))

    def test_docs_kept_beside_the_code_are_recorded(self) -> None:
        record = Record("c0ffee", "v1.2.0", ("docs",), {}, no_data=True)
        self.assertIn("data\tnone\n", record_text(record))
        self.assertEqual(parse_record(record_text(record)), record)

    def test_a_record_with_a_data_repo_says_nothing_of_it(self) -> None:
        self.assertNotIn("data", record_text(Record("c0ffee", "v1.2.0", ("docs",), {})))

    def test_a_line_of_another_kind_is_refused(self) -> None:
        with self.assertRaisesRegex(ValueError, "line 1: not from, take, file or data"):
            parse_record("other\tx\n")


class Seeds(unittest.TestCase):
    def test_the_whole_kit_starts_a_changelog_and_a_claude_file(self) -> None:
        whole = {"AGENTS.md", "scripts/changelog.py", "docs/a.md", ".claude/skills/v/SKILL.md"}
        self.assertEqual(set(seeds(whole)), {"CHANGELOG.md", "CLAUDE.md"})

    def test_a_take_without_their_users_starts_neither(self) -> None:
        self.assertEqual(seeds({"docs/a.md", "scripts/message.sh"}), {})

    def test_the_claude_file_loads_the_agents_file(self) -> None:
        self.assertEqual(seeds({"AGENTS.md", ".claude/skills/v/SKILL.md"}), {"CLAUDE.md": "@AGENTS.md\n"})

    def test_rules_taken_without_the_claude_skills_start_no_claude_file(self) -> None:
        self.assertEqual(seeds({"AGENTS.md"}), {})

    def test_claude_skills_taken_without_the_rules_start_no_claude_file(self) -> None:
        self.assertEqual(seeds({".claude/skills/v/SKILL.md"}), {})


class FilesThatMovedToTheDataRepo(unittest.TestCase):
    def test_an_untouched_file_leaves_the_code_repo(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {"a": "k"}, away=frozenset({"a"})), Step("a", DELETE, None, MOVED))

    def test_a_changed_file_stays_to_be_moved_by_hand(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {"a": "h"}, away=frozenset({"a"})), Step("a", LEAVE, None, STRANDED))

    def test_a_file_already_gone_is_forgotten(self) -> None:
        self.assertEqual(one({}, {"a": "k"}, {}, away=frozenset({"a"})), Step("a", LEAVE, None, ""))


class Split(unittest.TestCase):
    def test_docs_rules_and_skills_go_to_the_data_repo(self) -> None:
        kit = {
            "AGENTS.md": 1,
            "ASSURANCE.md": 2,
            "CONTRIBUTING.md": 3,
            "docs/a.md": 4,
            ".claude/skills/v/SKILL.md": 5,
            "scripts/a.sh": 6,
            "docsy/b.md": 7,
            "quality/levels.txt": 8,
        }
        code, data = split(kit)
        self.assertEqual(
            set(data), {"AGENTS.md", "ASSURANCE.md", "CONTRIBUTING.md", "docs/a.md", ".claude/skills/v/SKILL.md"}
        )
        self.assertEqual(set(code), {"scripts/a.sh", "docsy/b.md", "quality/levels.txt"})


class Filled(unittest.TestCase):
    def test_the_names_of_both_repos_are_filled_in(self) -> None:
        template = {"README.md": (b"__DATA__ holds the docs of __NAME__", 0o644)}
        self.assertEqual(filled(template, "web", "web-data"), {"README.md": (b"web-data holds the docs of web", 0o644)})


class DataDir(unittest.TestCase):
    def test_a_public_repo_takes_a_data_repo_beside_it(self) -> None:
        self.assertEqual(data_dir(Path("/src/web"), None, ""), Path("/src/web-data"))

    def test_a_private_repo_keeps_the_kit_in_one_place(self) -> None:
        self.assertIsNone(data_dir(Path("/src/web"), None, " private\n"))

    def test_the_data_repo_that_holds_the_code_is_taken(self) -> None:
        held = Path("/src/web-data")
        self.assertEqual(data_dir(Path("/src/web-data/web"), None, "", held), held)

    def test_a_data_repo_named_is_taken_even_by_a_private_repo(self) -> None:
        self.assertEqual(data_dir(Path("/src/web"), "/src/notes", "private\n"), Path("/src/notes"))


class DocsBeside(unittest.TestCase):
    def test_asked_for_keeps_them_beside(self) -> None:
        self.assertTrue(docs_beside(asked=True, data=None, recorded=False))

    def test_recorded_keeps_them_beside(self) -> None:
        self.assertTrue(docs_beside(asked=False, data=None, recorded=True))

    def test_a_data_repo_named_moves_them_there(self) -> None:
        self.assertFalse(docs_beside(asked=False, data="../web-data", recorded=True))

    def test_neither_puts_them_in_a_data_repo(self) -> None:
        self.assertFalse(docs_beside(asked=False, data=None, recorded=False))

    def test_both_asked_for_is_refused(self) -> None:
        with self.assertRaisesRegex(ValueError, "--data and --no-data: name one"):
            docs_beside(asked=True, data="../web-data", recorded=False)


class Beside(unittest.TestCase):
    def test_a_data_repo_beside_the_code_is_fine(self) -> None:
        self.assertIsNone(beside_problem(Path("/src/web"), Path("/src/web-data")))

    def test_a_data_repo_holding_the_code_is_fine(self) -> None:
        self.assertIsNone(beside_problem(Path("/src/web-data/web"), Path("/src/web-data")))

    def test_a_data_repo_elsewhere_is_refused(self) -> None:
        self.assertEqual(
            beside_problem(Path("/src/web"), Path("/src/other/web-data")),
            "/src/other/web-data neither holds web nor sits beside it",
        )

    def test_a_name_with_other_characters_is_refused(self) -> None:
        self.assertEqual(beside_problem(Path("/src/my app"), Path("/src/x")), "my app is not a plain repo name")
        self.assertEqual(beside_problem(Path("/src/app"), Path("/src/x y")), "x y is not a plain repo name")


if __name__ == "__main__":
    unittest.main()
