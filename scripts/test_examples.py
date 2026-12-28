import tempfile
import unittest
from pathlib import Path

from examples import missing

FENCE = "`" * 3


def found(source: str, doc: str) -> list[str]:
    with tempfile.TemporaryDirectory() as folder:
        (Path(folder) / "add.md").write_text(doc)
        (Path(folder) / "lib.rs").write_text(source)
        return [line.split(": ", 1)[1] for line in missing(Path(folder) / "lib.rs")]


class Examples(unittest.TestCase):
    def test_an_included_document_with_an_example_is_enough(self) -> None:
        source = '#[doc = include_str!("add.md")]\n#[must_use]\npub const fn add() {}\n'
        self.assertEqual(found(source, f"Adds.\n\n{FENCE}rust,no_run\nadd();\n{FENCE}\n"), [])

    def test_prose_alone_and_an_ignored_block_are_not(self) -> None:
        source = '#[doc = include_str!("add.md")]\npub fn add() {}\n'
        self.assertEqual(found(source, "Adds.\n"), ["add has no example"])
        self.assertEqual(found(source, f"{FENCE}rust,ignore\nadd();\n{FENCE}\n"), ["add has no example"])

    def test_a_private_function_needs_none(self) -> None:
        self.assertEqual(found("pub(crate) fn add() {}\nfn sum() {}\n", ""), [])


if __name__ == "__main__":
    unittest.main()
