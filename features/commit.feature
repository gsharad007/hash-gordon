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

  Scenario: A subject may name the AI of a game, never a tool that wrote the change
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    Then scripts/message.sh takes "Fixing the AI controller" as a subject
    And scripts/message.sh refuses "Adding the parser, AI-generated" as a subject, naming tool attribution
    And scripts/message.sh refuses "Adding the parser written by AI" as a subject, naming tool attribution
