import os
import pathlib
import subprocess
import tempfile
import unittest

import comments

TIMEOUT = 120

SHA = "3d3c42e5aac5ba805825da76410c181273ba90b1"


def lines_flagged(name: str, text: str) -> list[int]:
    return [line for line, _ in comments.findings(name, text)]


class RustComments(unittest.TestCase):
    def test_code_without_comments_passes(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "let x = 1;\n"), [])

    def test_plain_comment_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "let x = 1;\n// explain x\n"), [2])

    def test_warning_prefixes_pass(self) -> None:
        text = "// HACK: peer v1 omits the tag\nlet a = 1;\n// WORKAROUND: sdk bug\n"
        text += "let b = 2; // WHY: vendor resets it\n"
        self.assertEqual(lines_flagged("a.rs", text), [])

    def test_lowercase_or_safety_prefix_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "// workaround: old style\nx();\n// SAFETY: aligned\n"), [1, 3])

    def test_doc_comment_prose_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "/// item doc\nfn f() {}\n//! module doc\n"), [1, 3])

    def test_source_link_passes(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "// Kahan summation: https://doi.org/10.1145/363707.363723\n"), [])

    def test_block_comment_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "let a = 1; /* note */\n"), [1])

    def test_two_comment_lines_in_a_row_are_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "// HACK: one\n// HACK: two\nx();\n"), [1])

    def test_slashes_inside_a_string_pass(self) -> None:
        self.assertEqual(lines_flagged("a.rs", 'let url = "https://example.com"; let p = "a//b";\n'), [])

    def test_doc_attribute_passes(self) -> None:
        self.assertEqual(lines_flagged("a.rs", '#![doc = include_str!("../README.md")]\n'), [])


DOCTEST = "/// ```\n/// # use a::f;\n/// assert_eq!(f(2), 4);\n/// ```\nfn f() {}\n"
LEAN = "/// ```lean\n/// theorem t : 1 + 1 = 2 := rfl\n/// ```\n"


class TestedDocComments(unittest.TestCase):
    def test_a_doc_comment_holding_only_a_doctest_passes(self) -> None:
        self.assertEqual(lines_flagged("a.rs", DOCTEST), [])

    def test_doctest_attributes_rustdoc_runs_or_compiles_pass(self) -> None:
        for info in ("rust", "should_panic", "no_run", "compile_fail", "rust,edition2021"):
            self.assertEqual(lines_flagged("a.rs", DOCTEST.replace("/// ```\n/// #", f"/// ```{info}\n/// #")), [])

    def test_blank_doc_lines_between_examples_pass(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "//! ```\n//! f();\n//! ```\n//!\n//! ```\n//! g();\n//! ```\n"), [])

    def test_prose_beside_a_doctest_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "/// Doubles x.\n" + DOCTEST), [1])

    def test_an_example_no_tool_runs_is_flagged(self) -> None:
        for info in ("ignore", "text", "python"):
            self.assertEqual(lines_flagged("a.rs", DOCTEST.replace("/// ```\n/// #", f"/// ```{info}\n/// #")), [1])

    def test_an_unclosed_example_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "/// ```\n/// f();\nfn f() {}\n"), [1])

    def test_a_comment_inside_a_doctest_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.rs", "/// ```\n/// f(); // explain\n/// ```\n"), [2])

    def test_a_lean_proof_in_a_doc_comment_passes_in_rust_and_cpp(self) -> None:
        self.assertEqual(lines_flagged("a.rs", LEAN), [])
        self.assertEqual(lines_flagged("a.h", LEAN), [])

    def test_a_cpp_doc_comment_holds_no_rust_example(self) -> None:
        self.assertEqual(lines_flagged("a.h", "/// ```\n/// f();\n/// ```\n"), [1])

    def test_a_comment_inside_a_lean_proof_is_flagged(self) -> None:
        self.assertEqual(
            lines_flagged("a.rs", "/// ```lean\n/// -- explain\n/// theorem t : True := trivial\n/// ```\n"), [2]
        )

    def test_comments_after_a_tested_doc_comment_still_count_as_a_run(self) -> None:
        self.assertEqual(lines_flagged("a.rs", LEAN + "// HACK: one\n// HACK: two\n"), [4])

    def test_drop_docs_keeps_tested_doc_comments(self) -> None:
        self.assertEqual(comments.drop_docs("/// Doubles x.\n" + DOCTEST), DOCTEST)


class LeanInDocComments(unittest.TestCase):
    def test_each_lean_fence_is_given_with_its_line(self) -> None:
        text = "fn f() {}\n" + LEAN + "/// ```\n/// f();\n/// ```\n" + LEAN
        proof = "theorem t : 1 + 1 = 2 := rfl\n"
        self.assertEqual(comments.lean_blocks("a.rs", text), [(2, proof), (8, proof)])

    def test_a_file_in_no_slash_language_has_none(self) -> None:
        self.assertEqual(comments.lean_blocks("a.py", LEAN), [])


class Doctests(unittest.TestCase):
    def test_a_docstring_of_doctest_examples_passes(self) -> None:
        text = 'def f(x: int) -> int:\n    """\n    >>> f(2)\n    4\n\n    >>> f(3)\n    6\n    """\n    return 2 * x\n'
        self.assertEqual(lines_flagged("a.py", text), [])

    def test_a_docstring_with_prose_beside_its_examples_is_flagged(self) -> None:
        text = 'def f(x: int) -> int:\n    """\n    Doubles x.\n\n    >>> f(2)\n    4\n    """\n    return 2 * x\n'
        self.assertEqual(lines_flagged("a.py", text), [2])

    def test_prose_after_an_example_and_a_blank_line_is_flagged(self) -> None:
        text = 'def f() -> int:\n    """\n    >>> f()\n    1\n\n    More words.\n    """\n    return 1\n'
        self.assertEqual(lines_flagged("a.py", text), [2])


class HashComments(unittest.TestCase):
    def test_usage_line_near_the_top_passes(self) -> None:
        self.assertEqual(lines_flagged("a.py", "#!/usr/bin/env python3\n# usage: a.py x\nprint(1)\n"), [])

    def test_usage_line_lower_down_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.py", "x = 1\ny = 2\nz = 3\n# usage: a.py\n"), [4])

    def test_docstring_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.py", 'def f() -> None:\n    """Doc."""\n'), [2])

    def test_inline_waivers_are_flagged(self) -> None:
        text = "x = 1  # noqa: E501\ny = 2  # type: ignore\nz = 3  # pyright: ignore\n"
        self.assertEqual(lines_flagged("a.py", text), [1, 2, 3])

    def test_hash_inside_a_string_passes(self) -> None:
        self.assertEqual(lines_flagged("a.py", 'x = "# not a comment"\n'), [])

    def test_shellcheck_source_passes_and_disable_is_flagged(self) -> None:
        text = "#!/usr/bin/env bash\n# usage: a.sh\n# shellcheck source=lib.sh\nx=1\n# shellcheck disable=SC2086\n"
        self.assertEqual(lines_flagged("a.sh", text), [5])

    def test_powershell_requires_on_the_first_line_passes(self) -> None:
        self.assertEqual(lines_flagged("a.ps1", "#Requires -Version 7.4\n# usage: a.ps1\nWrite-Output 1\n"), [])

    def test_powershell_requires_lower_down_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("a.ps1", "Write-Output 1\n#Requires -Version 7.4\n"), [2])

    def test_shell_length_and_prefix_expansions_pass(self) -> None:
        self.assertEqual(lines_flagged("a.sh", 'echo "${#files[@]}" "${path##*/}" $#\n'), [])

    def test_pinned_action_version_passes(self) -> None:
        self.assertEqual(lines_flagged("ci.yml", f"      - uses: actions/checkout@{SHA} # v7.0.1\n"), [])

    def test_tag_pinned_action_comment_is_flagged(self) -> None:
        self.assertEqual(lines_flagged("ci.yml", "      - uses: actions/checkout@v4 # v4\n"), [1])

    def test_toml_why_passes(self) -> None:
        self.assertEqual(lines_flagged("a.toml", "# WHY: the vendor caps this at 4\nx = 4\n"), [])


class OtherLanguages(unittest.TestCase):
    def test_cpp_waiver_is_flagged_and_why_passes(self) -> None:
        self.assertEqual(lines_flagged("a.cpp", "int x; // NOLINT\nint y; // WHY: engine order\n"), [1])

    def test_lean_comments(self) -> None:
        text = "-- explain\ntheorem t : True := trivial\n-- WHY: core lacks it\n/- block -/\n"
        self.assertEqual(lines_flagged("a.lean", text), [1, 4])

    def test_unknown_files_are_ignored(self) -> None:
        self.assertEqual(lines_flagged("notes.md", "# Title\n"), [])


class Checked(unittest.TestCase):
    def test_source_in_a_known_language_is_checked(self) -> None:
        self.assertTrue(comments.is_checked("scripts/a.py"))

    def test_vendored_and_tool_written_files_are_not(self) -> None:
        names = ["vendor/x/a.rs", "spikes/a.rs", "supply-chain/config.toml", "supply-chain/audits.toml"]
        self.assertEqual([n for n in names if comments.is_checked(n)], [])

    def test_a_file_in_no_known_language_is_not(self) -> None:
        self.assertFalse(comments.is_checked("README.md"))


class Rewrite(unittest.TestCase):
    def test_delete_keeps_the_code(self) -> None:
        self.assertEqual(comments.rewrite("a.rs", "let x = 1; // explain", "delete"), "let x = 1;")

    def test_delete_drops_a_comment_only_line(self) -> None:
        self.assertIsNone(comments.rewrite("a.py", "    # explain", "delete"))

    def test_mark_adds_the_prefix(self) -> None:
        self.assertEqual(comments.rewrite("a.sh", "x=1 # sdk bug", "WORKAROUND"), "x=1 # WORKAROUND: sdk bug")

    def test_drop_docs_removes_doc_lines(self) -> None:
        self.assertEqual(comments.drop_docs("/// doc\n//! mod\nfn f() {}\n"), "fn f() {}\n")


class Tracked(unittest.TestCase):
    def test_files_deleted_but_not_staged_are_left_out_and_spaces_kept(self) -> None:
        where = tempfile.TemporaryDirectory()
        self.addCleanup(where.cleanup)
        root = pathlib.Path(where.name)
        for name in ("gone.py", "my notes.py", "kept.py"):
            (root / name).write_text("x = 1\n")
        subprocess.run(["git", "init", "-q"], cwd=root, check=True, timeout=TIMEOUT)
        subprocess.run(["git", "add", "-A"], cwd=root, check=True, timeout=TIMEOUT)
        (root / "gone.py").unlink()
        self.addCleanup(os.chdir, pathlib.Path.cwd())
        os.chdir(root)
        self.assertEqual(comments.tracked([]), [pathlib.Path("kept.py"), pathlib.Path("my notes.py")])


if __name__ == "__main__":
    unittest.main()
