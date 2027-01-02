Feature: Releasing a version other repos can pin
  A release dates the changelog, commits and makes an annotated tag, with or without a Cargo.toml,
  so git push --follow-tags sends the tag and the release workflow publishes its notes.

  Scenario: Releasing a repo with no Cargo.toml
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    When the copy releases 0.1.0
    Then its changelog dates 0.1.0 today
    And its last commit is "Releasing 0.1.0"
    And that commit and its tag are by the repo's owner, not the user git is set up with
    And v0.1.0 is an annotated tag on that commit
    And the notes for 0.1.0 list the change
    And publishing v0.1.0 creates a release with those notes and no packages

  Scenario: A workspace of libraries is released as source, and one with a binary as binaries
    Given a copy of this repo with a Cargo workspace of one library
    Then scripts/release-kind.sh says kind=source in the copy
    When the library gains a binary
    Then scripts/release-kind.sh says kind=binaries in the copy

  Scenario: A version whose tag exists is refused before anything changes
    Given a copy of this repo, with a change under Unreleased and no Cargo.toml
    And the copy already has the tag v0.1.0
    When the copy tries to release 0.1.0
    Then it is refused, naming v0.1.0 exists
    And its last commit is "Planting a change"
    And the copy has nothing new to commit

  Scenario: Releasing a Cargo workspace sets the workspace version, not a dependency's
    Given a copy of this repo with a Cargo workspace whose dependency table names a version first
    When the copy releases 0.2.0
    Then its Cargo.toml sets the workspace version to 0.2.0 and keeps the dependency at 1.0
    And scripts/workspace.py version says 0.2.0 in the copy

  Scenario: Packaging lists a checksum for every file it made, and for no other
    Given a copy of this repo with a built program
    When the copy packages it for linux
    Then its checksums match the files made: .tar.gz
    When the copy packages it for windows
    Then its checksums match the files made: -setup.exe and .zip

  Scenario: Installing on Linux starts it at login unless asked not to, and only for a folder it can name
    Given a package for Linux
    When it is installed under a home named plain
    Then it starts at login
    When it is installed under a home named quiet with --no-start
    Then it does not start at login
    When it is installed under a home named cash$
    Then it does not start at login

  Scenario: Installing on a Linux desktop starts it at once
    Given a package for Linux
    When it is installed on a desktop under a home named plain
    Then the tray under plain was started

  Scenario: The extension takes the workspace's version, so each release is a new one to sign
    Given a copy of this repo with a built program
    When the copy builds the extension
    Then the extension it built says 0.0.1

  Scenario: Uninstalling on Linux takes back what the programs set up
    Given a package for Linux
    When it is installed under a home named plain
    And it is uninstalled under a home named plain
    Then the programs under plain were last asked to "browser remove", "icons remove" and "menu remove"

  Scenario: Installing on Linux puts it in the applications menu and says how to start it
    Given a package for Linux
    When it is installed under a home named plain
    Then it is listed in the applications menu of plain
    And it gives the whole path that starts it under plain
    When it is uninstalled under a home named plain
    Then it is not listed in the applications menu of plain

  Scenario: Installing where the browser is a Snap or Flatpak warns that it cannot reach the app
    Given a package for Linux
    And a Snap Firefox under a home named snappy
    When it is installed under a home named snappy
    Then it warns that the browser cannot start the helper

  Scenario: Uninstalling on Linux stops what is running
    Given a package for Linux
    When it is installed under a home named plain
    And its tray is left running under plain
    And it is uninstalled under a home named plain
    Then the tray left running has stopped
