Feature: Checking only what a change can break
  scripts/check/selftest.sh proves the checks can fail, so a pull request or push runs it only when a
  check or its config changed. Release-profile tests and the crates a push did not touch are left to
  CI's nightly run, releases and pull requests.

  Scenario: The selftest is skipped when no check or config changed
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy changes CHANGELOG.md
    And the copy changes quality/coverage.txt
    And the copy runs "scripts/check/selftest.sh --changed HEAD spaces"
    Then it passes, saying skip: no check or config changed since HEAD

  Scenario: The selftest runs when a check changed
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy changes scripts/check/spaces.sh
    And the copy runs "scripts/check/selftest.sh --changed HEAD spaces"
    Then it passes, saying 1 planted violations tried

  Scenario: The selftest runs when the base is not known
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy runs "scripts/check/selftest.sh --changed 0000000000000000000000000000000000000000 spaces"
    Then it passes, saying 1 planted violations tried

  Scenario: A push tests the crates it changed, and pull requests test in debug alone
    Given a copy of this repo with a workspace of one crate and its tests
    When the copy runs "scripts/test-changed.sh HEAD"
    Then it passes, saying skip: no crate changed since HEAD
    When the copy gains a test in crates/planted that only a debug build runs
    And the copy runs "scripts/test-changed.sh HEAD"
    Then it passes, saying only_in_debug
    And the copy runs "scripts/check/test.sh --debug"
    And it passes, saying only_in_debug
    When the copy runs "scripts/check/test.sh"
    Then it is refused, naming tests that run in one profile but not the other

  Scenario: A pull request tests the crates its change reaches
    Given a copy of this repo with a workspace of one crate and its tests
    When the copy runs "scripts/check/test.sh --affected HEAD"
    Then it passes, saying skip: no crate reached by a change since HEAD
    When the copy changes crates/planted/src/tests.rs
    And the copy runs "scripts/check/test.sh --affected HEAD"
    Then it passes, saying test tests::always

  Scenario: A pull request is blocked by mutants only in held crates
    Given a copy of this repo with a workspace of one crate and its tests
    When the copy gains a function in crates/planted that no test pins
    And the copy runs "scripts/check/mutants.sh --diff HEAD"
    Then it passes, saying skip: no crate is held by mutation testing
    And the copy runs "scripts/check/mutants.sh --report"
    And it passes, saying survivors, not held
    When the copy holds the crate planted in quality/mutants.txt
    And the copy runs "scripts/check/mutants.sh --diff HEAD"
    Then it is refused, naming the tests missed the mutants

  Scenario: A release waits for a green nightly on its commit
    Given a copy of this repo, whose newest commit no nightly has passed
    When the copy asks whether its newest commit may be released
    Then it is refused, naming no green nightly
    When the copy asks the same, naming the tag v1.0.0 to run on
    Then it is refused, naming started one on v1.0.0
    And its GitHub was asked to run ci.yml on v1.0.0
    When a nightly run passes on its newest commit
    And the copy asks whether its newest commit may be released
    Then it passes, saying https://example.com/run/2

  Scenario: Only the changed check is proven again
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy changes scripts/check/spaces.sh
    And the copy runs "scripts/check/selftest.sh --changed HEAD"
    Then it passes, saying 1 planted violations tried

  Scenario: The commit checks look at what is staged
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy stages a new file, notes.toml
    And the copy runs "scripts/verify.sh commit"
    Then it passes, saying == toml
    And the output does not say == python

  Scenario: A night with nothing new is skipped
    Given a copy of this repo, whose last green nightly ran its newest commit
    When the copy asks on a Tuesday whether the nightly run is due
    Then it passes, saying due=no
    When the copy asks on a Monday whether the nightly run is due
    Then it passes, saying due=yes

  Scenario: A failed night opens one issue and comments on it the next time
    Given a copy of this repo, with a GitHub that has no open issue
    When the copy reports a failed night
    Then its GitHub was asked to open an issue titled Nightly run failed
    Given its GitHub now has that issue open
    When the copy reports a failed night
    Then its GitHub was asked to comment on it
