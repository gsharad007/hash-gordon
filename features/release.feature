Feature: Releasing a version other repos can pin
  A release dates the changelog, sets the repo's version, commits on a branch and opens a pull
  request. Merging it makes the annotated tag and publishes the notes.

  Scenario: Releasing from the default branch opens a pull request from a new branch
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When the copy releases 0.1.0
    Then the copy is on the branch releasing-0.1.0, pushed to its remote
    And its changelog dates 0.1.0 today
    And its last commit is "Releasing 0.1.0"
    And that commit is by the repo's owner, not the user git is set up with
    And a pull request from releasing-0.1.0 into main is opened, titled "Releasing 0.1.0"
    And the copy has no tag v0.1.0

  Scenario: Releasing from another branch commits on it
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And the copy is on the branch adding-a-thing
    When the copy releases 0.1.0
    Then the copy is on the branch adding-a-thing, pushed to its remote
    And a pull request from adding-a-thing into main is opened, titled "Releasing 0.1.0"

  Scenario: Releasing on a branch that is named
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When the copy releases 0.1.0 on the branch releasing-the-first
    Then the copy is on the branch releasing-the-first, pushed to its remote

  Scenario: A branch name the checks would refuse is refused before anything changes
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When the copy tries to release 0.1.0 on the branch release/0.1.0
    Then it is refused, naming branch must say what it adds
    And its last commit is "Planting a change"
    And the copy has nothing new to commit

  Scenario: A release is by the owner even when the environment names someone else
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When with someone else named in its environment, the copy releases 0.1.0
    Then that commit is by the repo's owner, not the user git is set up with

  Scenario: Each repo says which files hold its version
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And its quality/set-version.sh writes the version to VERSION
    When the copy releases 0.1.0
    Then its last commit holds VERSION saying 0.1.0

  Scenario: A release whose pull request could not be opened is finished by running it again
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And GitHub refuses the next pull request
    When the copy tries to release 0.1.0
    Then it is refused, naming refused by GitHub
    When the copy releases 0.1.0
    Then a pull request from releasing-0.1.0 into main is opened, titled "Releasing 0.1.0"
    And its last commit is "Releasing 0.1.0"

  Scenario: Merging the release pull request tags the merge and publishes the notes
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    Then after the merge scripts/release-tag.sh names no tag
    When the copy releases 0.1.0
    And its pull request is merged and main moves on
    Then after the merge scripts/release-tag.sh names v0.1.0
    And v0.1.0 is an annotated tag on the merge, by its author, on the remote
    And the notes for 0.1.0 list the change
    And publishing v0.1.0 creates a release with those notes and no packages
    And after the merge scripts/release-tag.sh names no tag

  Scenario: Tagging a private repo sends the token with every call to the remote
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When the copy releases 0.1.0
    And its pull request is merged and main moves on
    And the remote answers only a call that carries the token
    Then after the merge scripts/release-tag.sh names v0.1.0

  Scenario: A version taken back and released again is tagged where it came back
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    When 0.1.0 is merged, taken back and merged again
    Then after the merge scripts/release-tag.sh names v0.1.0
    And v0.1.0 is an annotated tag on the merge, by its author, on the remote

  Scenario: A repo with no changelog has no release due
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And the copy has no CHANGELOG.md
    Then after the merge scripts/release-tag.sh names no tag

  Scenario: A release with a fix committed on top is finished by running it again
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And GitHub refuses the next pull request
    When the copy tries to release 0.1.0
    And a fix is committed on top of the release
    And the copy releases 0.1.0
    Then a pull request from releasing-0.1.0 into main is opened, titled "Releasing 0.1.0"
    And the copy is on the branch releasing-0.1.0, pushed to its remote

  Scenario: A version hook that fails releases nothing
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And its quality/set-version.sh fails after writing to a tracked file
    When the copy tries to release 0.1.0
    Then it is refused, naming nothing was released
    And its last commit is "Planting a change"
    And the copy has nothing new to commit
    And the copy is on the branch main

  Scenario: A workspace of libraries is released as source, and one with a binary as binaries
    Given a copy of this repo with a Cargo workspace of one library
    Then scripts/release-kind.sh says kind=source in the copy
    When the library gains a binary
    Then scripts/release-kind.sh says kind=binaries in the copy

  Scenario: A version whose tag exists is refused before anything changes
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And the copy already has the tag v0.1.0
    When the copy tries to release 0.1.0
    Then it is refused, naming v0.1.0 exists
    And its last commit is "Planting a change"
    And the copy has nothing new to commit

  Scenario: A version tagged only on the remote is refused
    Given a copy ready to release, with a change under Unreleased and no Cargo.toml
    And the remote already has the tag v0.1.0
    When the copy tries to release 0.1.0
    Then it is refused, naming v0.1.0 exists
    And its last commit is "Planting a change"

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
