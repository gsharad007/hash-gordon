Feature: Committing and pushing as the repo owner
  scripts/commit.sh checks a change before it commits it as the repo owner, and never sweeps in a file
  nobody added. The hygiene check that runs before each push finds the commits not yet on the default
  branch, whatever that branch is named.

  Scenario: A failed amend keeps the last commit
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy amends its last commit with a file that is not ASCII
    Then the checks refuse it
    And its last commit is "Planting a change"

  Scenario: A file nobody added is never swept into a commit
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    And the copy has a Lean build in .lake and a file nobody added, notes.txt
    When the copy commits "Adding notes"
    Then it is refused, naming notes.txt: not added
    And the refusal does not name .lake
    And its last commit is "Planting a change"

  Scenario: The hygiene check finds a default branch that is not main
    Given app, a clone of a repo whose default branch is trunk
    When app commits "Adding a note"
    Then scripts/check-hygiene.sh passes in app
    When app commits "fix the note"
    Then scripts/check-hygiene.sh fails in app, naming opens with: fix

  Scenario: A branch pushed to a new remote checks what it has not pushed
    Given app, a repo pushed to a new remote as the branch work
    Then scripts/check-hygiene.sh passes in app
    When app commits "fix the note"
    Then scripts/check-hygiene.sh fails in app, naming opens with: fix

  Scenario: Only the people a repo lists may commit, and the fix maps the rest
    Given app, a repo pushed to a new remote as the branch work
    And app lists only owner <owner@example.com> in quality/authors.txt
    When dev <dev@example.com> commits "Adding a note" in app
    Then scripts/check-hygiene.sh fails in app, naming dev <dev@example.com>
    When app maps dev <dev@example.com> to owner <owner@example.com> with scripts/fix_git_authors.py --apply
    Then scripts/check-hygiene.sh passes in app

  Scenario: Dependabot's commits and pull requests pass as they are
    Given app, a repo pushed to a new remote as the branch work
    And app lists only owner <owner@example.com> in quality/authors.txt
    When Dependabot commits an update in app
    Then scripts/check-hygiene.sh passes in app
    And scripts/check/pr.sh passes a pull request by dependabot[bot] titled "Bump ruff from 1 to 2"
    And scripts/check/pr.sh fails a pull request by someone titled "Bump ruff from 1 to 2"
    When dev <dev@example.com> commits "Adding a note" in app
    Then scripts/check-hygiene.sh fails in app, naming dev <dev@example.com>

  Scenario: A subject may name the AI of a game, never a tool that wrote the change
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    Then scripts/message.sh takes "Fixing the AI controller" as a subject
    And scripts/message.sh refuses "Adding the parser, AI-generated" as a subject, naming tool attribution
    And scripts/message.sh refuses "Adding the parser written by AI" as a subject, naming tool attribution

  Scenario: A message is plain English with no markup
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    Then scripts/message.sh takes "Updating ruff to 0.17.6 (#12)" as a subject
    And scripts/message.sh refuses "Adding `ruff`" as a subject, naming markup
    And scripts/message.sh refuses "Adding **bold** notes" as a subject, naming markup
    And scripts/message.sh refuses "Adding <b>notes</b>" as a subject, naming markup
    And scripts/message.sh refuses "Adding [notes](notes.md)" as a subject, naming markup
    And scripts/message.sh refuses "Adding notes from https://example.com" as a subject, naming markup

  Scenario: A branch name says what the branch adds
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    Then scripts/message.sh takes "adding-commit-hooks" as a branch
    And scripts/message.sh refuses "task/project-thread-x1" as a branch, naming branch
    And scripts/message.sh refuses "work" as a branch, naming branch
    And scripts/check/pr.sh fails a pull request from the branch task/hooks
    And scripts/check/pr.sh passes a pull request from the branch adding-hooks
