import importlib
import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

MUTANT = importlib.import_module("try-mutant")
SOURCE = "a + b\n"


class TryMutant(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name) / "lib.rs"
        self.path.write_text(SOURCE)

    def outcome(self, *command: str) -> tuple[int, str]:
        out = io.StringIO()
        with redirect_stdout(out):
            code: int = MUTANT.main([str(self.path), "+", "-", "--", *command])
        return code, out.getvalue().strip()

    def test_a_mutant_the_command_fails_on_is_caught_and_undone(self) -> None:
        self.assertEqual(self.outcome("false"), (0, "caught"))
        self.assertEqual(self.path.read_text(), SOURCE)

    def test_a_mutant_the_command_passes_is_missed(self) -> None:
        self.assertEqual(self.outcome("true"), (1, "MISSED"))

    def test_a_mutant_that_hangs_the_command_is_caught_and_undone(self) -> None:
        with mock.patch.object(MUTANT, "TIMEOUT", 0.2):
            self.assertEqual(self.outcome("sleep", "5"), (0, "caught: the command ran past 0.2s"))
        self.assertEqual(self.path.read_text(), SOURCE)


if __name__ == "__main__":
    unittest.main()
