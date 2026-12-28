import unittest

from code_only import includes, strays

NOTHING: frozenset[str] = frozenset()


def flagged(*paths: str, included: frozenset[str] = NOTHING, packages: frozenset[str] = NOTHING) -> list[str]:
    return strays(paths, included, packages)


class DocsAndAgentFiles(unittest.TestCase):
    def test_rules_docs_and_skills_are_flagged(self) -> None:
        listed = ("AGENTS.md", "CLAUDE.md", "CONTRIBUTING.md", "docs/plan.png", ".claude/settings.json", "notes.rst")
        self.assertEqual(flagged(*listed), list(listed))

    def test_markdown_anywhere_is_flagged(self) -> None:
        self.assertEqual(
            flagged("src/notes.md", ".github/copilot-instructions.md"),
            ["src/notes.md", ".github/copilot-instructions.md"],
        )

    def test_agent_folders_anywhere_are_flagged(self) -> None:
        self.assertEqual(
            flagged("tools/.cursor/rules.json", ".cursorrules"), ["tools/.cursor/rules.json", ".cursorrules"]
        )

    def test_code_scripts_and_configs_pass(self) -> None:
        self.assertEqual(
            flagged("src/lib.rs", "scripts/a.sh", "quality/levels.txt", "features/a.feature", "docsy/a.rs"), []
        )


class WhatACodeRepoKeeps(unittest.TestCase):
    def test_license_readme_security_and_changelog_at_the_root_pass(self) -> None:
        self.assertEqual(flagged("LICENSE", "LICENSE-MIT.md", "README.md", "SECURITY.md", "CHANGELOG.md"), [])

    def test_the_same_names_deeper_down_are_flagged(self) -> None:
        self.assertEqual(flagged("src/SECURITY.md", "tools/CHANGELOG.md"), ["src/SECURITY.md", "tools/CHANGELOG.md"])

    def test_github_templates_pass(self) -> None:
        self.assertEqual(flagged(".github/PULL_REQUEST_TEMPLATE.md", ".github/ISSUE_TEMPLATE/bug.md"), [])

    def test_test_data_passes(self) -> None:
        self.assertEqual(flagged("tests/data/sample.md", "crates/a/testdata/x.md", "fixtures/a.rst"), [])

    def test_a_package_readme_passes(self) -> None:
        self.assertEqual(
            flagged("crates/a/README.md", "crates/b/README.md", packages=frozenset({"crates/a"})),
            ["crates/b/README.md"],
        )

    def test_a_doc_the_code_includes_passes(self) -> None:
        self.assertEqual(
            flagged("crates/a/docs/add.md", "crates/a/docs/notes.md", included=frozenset({"crates/a/docs/add.md"})),
            ["crates/a/docs/notes.md"],
        )


class Includes(unittest.TestCase):
    def test_paths_resolve_from_the_file_that_includes_them(self) -> None:
        text = (
            '#![doc = include_str!("../README.md")]\n'
            '#[doc = include_str!( "../docs/add.md" )]\n'
            'const B: &[u8] = include_bytes!("data/b.bin");\n'
        )
        self.assertEqual(
            includes("crates/a/src/lib.rs", text),
            {"crates/a/README.md", "crates/a/docs/add.md", "crates/a/src/data/b.bin"},
        )

    def test_a_file_that_includes_nothing_names_nothing(self) -> None:
        self.assertEqual(includes("src/lib.rs", "pub fn f() {}\n"), set())


if __name__ == "__main__":
    unittest.main()
