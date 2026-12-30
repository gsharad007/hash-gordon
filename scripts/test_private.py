import unittest

from private import (
    ADVICE,
    EMAIL,
    HOME,
    HOST,
    NETWORK,
    TERM,
    Commit,
    added,
    allowed_email,
    cache_key,
    checked,
    cited,
    commits,
    findings,
    line_kinds,
    local_only,
    read_terms,
    written,
)

SHA = "0123456789abcdef0123456789abcdef01234567"
LOG = [
    f"commit {SHA}",
    "",
    "diff --git a/docs/a.md b/docs/a.md",
    "--- a/docs/a.md",
    "+++ b/docs/a.md",
    "@@ -1 +1,2 @@",
    " kept",
    "+see /home/alice/notes",
    "-gone /home/bob/notes",
    "diff --git a/old.txt b/old.txt",
    "deleted file mode 100644",
    "--- a/old.txt",
    "+++ /dev/null",
    "@@ -1 +0,0 @@",
    "-gone",
    f"commit {SHA[::-1]}",
    "",
    "diff --git a/my notes b/x.md b/my notes b/x.md",
    "remerge CONFLICT (content): Merge conflict in my notes b/x.md",
    "--- a/my notes b/x.md",
    "+++ b/my notes b/x.md",
    "@@ -1 +1,2 @@",
    "-- dropped",
    "+++ kept /home/carol",
    "diff --git a/.env b/.env",
    "new file mode 100644",
    "index 0000000..e69de29",
]


class Cited(unittest.TestCase):
    def test_only_the_addresses_in_the_audit_lock_are_let_through(self) -> None:
        found = [f"x:1: {EMAIL}: who", f"x:1: {HOME}: where"]
        self.assertEqual(cited("supply-chain/imports.lock", found), found[1:])
        self.assertEqual(cited("supply-chain/audits.toml", found), found)


class LineKinds(unittest.TestCase):
    def test_a_clean_line_has_none(self) -> None:
        self.assertEqual(line_kinds("cargo build --release"), [])

    def test_home_directories_are_found(self) -> None:
        for line in ("cd /home/alice/src", "open /Users/alice/Desktop", r"C:\Users\alice\src", "C:/Users/alice"):
            self.assertEqual(line_kinds(line), [HOME], line)

    def test_a_home_directory_under_wsl_is_found(self) -> None:
        self.assertEqual(line_kinds("/mnt/c/Users/alice/src"), [HOME])

    def test_generic_and_placeholder_homes_pass(self) -> None:
        for line in ("/home/runner/work", "/home/user/repo", "/Users/Shared", "/home/<you>/src", "/home/$USER"):
            self.assertEqual(line_kinds(line), [], line)

    def test_a_home_segment_inside_a_url_passes(self) -> None:
        self.assertEqual(line_kinds("https://example.com/home/alice"), [])

    def test_private_network_addresses_are_found(self) -> None:
        for line in ("ssh 10.0.0.12", "192.168.1.20:8080", "172.16.4.1/24", "169.254.169.254", "at 10.1.2.3."):
            self.assertEqual(line_kinds(line), [NETWORK], line)

    def test_public_addresses_and_versions_pass(self) -> None:
        for line in ("8.8.8.8", "172.32.0.1", "10.0.22621.0", "v10.0.0.1", "1.10.0.0.1", "10.0.0.256"):
            self.assertEqual(line_kinds(line), [], line)

    def test_internal_host_names_in_a_url_or_after_at_are_found(self) -> None:
        for line in ("http://nas.lan/share", "ssh://git@build.corp:22/x", "scp me@box.home.arpa:", "https://pc.local."):
            self.assertIn(HOST, line_kinds(line), line)

    def test_dotted_names_in_code_and_known_hosts_pass(self) -> None:
        for line in ("threading.local()", "module tools.local", "settings.local.json", "http://host.docker.internal"):
            self.assertEqual(line_kinds(line), [], line)

    def test_emails_outside_the_allowed_domains_are_found(self) -> None:
        self.assertEqual(line_kinds("mail alice@gmail.com"), [EMAIL])

    def test_an_email_at_an_internal_host_is_both(self) -> None:
        self.assertEqual(line_kinds("alice@nas.lan"), [HOST, EMAIL])

    def test_allowed_emails_and_versions_pass(self) -> None:
        for line in ("owner@example.com", "1+me@users.noreply.github.com", "git@github.com:o/r", "ruff@0.17.7"):
            self.assertEqual(line_kinds(line), [], line)


class AllowedEmail(unittest.TestCase):
    def test_reserved_and_noreply_addresses_are_allowed(self) -> None:
        for address in (
            "a@example.org",
            "a@mail.example.com",
            "a@x.example",
            "a@x.invalid",
            "noreply@github.com",
            "support@github.com",
            "9+a@users.noreply.github.com",
        ):
            self.assertTrue(allowed_email(address), address)

    def test_any_other_address_is_not(self) -> None:
        others = ("a@gmail.com", "noreply@company.com", "a@mail.lan", "a@example.com.evil.org", "a@github.com", "")
        for address in others:
            self.assertFalse(allowed_email(address), address)

    def test_git_is_allowed_only_at_a_public_forge(self) -> None:
        for address in ("git@github.com", "git@gitlab.com", "git@bitbucket.org", "git@codeberg.org"):
            self.assertTrue(allowed_email(address), address)
        for address in ("git@git.acme-corp.com", "git@gitlab.mycorp.com"):
            self.assertFalse(allowed_email(address), address)


class LocalOnly(unittest.TestCase):
    def test_local_files_are_local_only(self) -> None:
        for path in ("notes.local.md", ".claude/settings.local.json", ".env", "app/.env.prod", "compose.local.yml"):
            self.assertTrue(local_only(path), path)

    def test_direnv_and_named_env_files_are_local_only(self) -> None:
        for path in (".envrc", "app/.envrc", "prod.env", "deploy/local.env"):
            self.assertTrue(local_only(path), path)

    def test_agent_memory_is_local_only(self) -> None:
        for path in (".claude/memory/notes.md", ".claude/agent-memory/x.md", "sub/.claude/projects/p.jsonl"):
            self.assertTrue(local_only(path), path)

    def test_shared_files_and_env_examples_are_not(self) -> None:
        for path in ("CLAUDE.md", ".claude/settings.json", ".claude/skills/x/SKILL.md", ".env.example", "docs/env.md"):
            self.assertFalse(local_only(path), path)
        for path in ("example.env", "deploy/prod.sample.env", "template.env", ".envrc.example", "docs/.env/a.md"):
            self.assertFalse(local_only(path), path)


class Terms(unittest.TestCase):
    def test_blank_lines_and_carriage_returns_are_dropped(self) -> None:
        self.assertEqual(read_terms("Alice Example\r\n\n  \nnas-01\n"), ["alice example", "nas-01"])


class Added(unittest.TestCase):
    def test_only_added_lines_are_kept_with_their_commit_and_path(self) -> None:
        self.assertEqual(
            list(added(LOG)),
            [(SHA, "docs/a.md", "see /home/alice/notes"), (SHA[::-1], "my notes b/x.md", "++ kept /home/carol")],
        )


class Written(unittest.TestCase):
    def test_each_file_a_commit_adds_or_changes_is_listed_once(self) -> None:
        self.assertEqual(list(written(LOG)), [(SHA, "docs/a.md"), (SHA[::-1], "my notes b/x.md"), (SHA[::-1], ".env")])


class Commits(unittest.TestCase):
    def test_records_split_into_fields(self) -> None:
        text = f"{SHA}\x1fA\x1fC\x1fAdding x\n\x1e\n"
        self.assertEqual(commits(text), [Commit(SHA, "A", "C", "Adding x\n")])


class Checked(unittest.TestCase):
    def test_the_tips_a_pass_read_under_the_same_rules_and_terms_are_not_read_again(self) -> None:
        self.assertEqual(checked(f"k1 {SHA} {SHA[::-1]}\n", "k1"), [SHA, SHA[::-1]])

    def test_other_rules_or_terms_or_no_record_read_the_whole_history(self) -> None:
        for cached in (f"k0 {SHA}\n", "", f"{SHA} k1\n", "k1\n"):
            self.assertEqual(checked(cached, "k1"), [], cached)

    def test_the_key_changes_with_the_rules_and_with_the_terms(self) -> None:
        keys = {cache_key(b"rules", []), cache_key(b"rules", ["alice"]), cache_key(b"other", [])}
        self.assertEqual(len(keys), 3)


class Findings(unittest.TestCase):
    def test_each_kind_on_a_line_is_one_finding(self) -> None:
        self.assertEqual(
            findings("docs/a.md:3", "alice@nas.lan", []),
            [f"docs/a.md:3: {HOST}: alice@nas.lan", f"docs/a.md:3: {EMAIL}: alice@nas.lan"],
        )

    def test_terms_match_in_any_case(self) -> None:
        self.assertEqual(findings("x:1", "Ask ALICE Example", ["alice example"]), [f"x:1: {TERM}: Ask ALICE Example"])

    def test_patterns_can_be_left_out_for_rulebooks(self) -> None:
        self.assertEqual(findings("x:1", "/home/alice", [], patterns=False), [])

    def test_the_advice_names_the_guideline_and_the_way_out(self) -> None:
        self.assertIn("docs/public-private.md", ADVICE)
        self.assertIn("quality/visibility.txt", ADVICE)
        self.assertNotIn("noreply", ADVICE)


if __name__ == "__main__":
    unittest.main()
