Feature: Riding out a brief network outage
  Setup and the checks that download try a failed download again after a pause, three tries in all,
  so a brief outage does not fail a run, while one that lasts still does.

  Scenario: A toolchain left half installed is removed and installed again
    Given a copy of this repo whose rustup fails its first install
    When scripts/setup-rust.sh runs in the copy
    Then it passes, after removing the half-installed toolchain and installing it again

  Scenario: A toolchain rustup reports installed without cargo is installed again
    Given a copy of this repo whose rustup first leaves the toolchain without cargo
    When scripts/setup-rust.sh runs in the copy
    Then it passes, after finding no cargo, removing the toolchain and installing it again

  Scenario: A download that keeps failing still fails
    Given a copy of this repo whose rustup always fails to install
    When scripts/setup-rust.sh runs in the copy
    Then it fails after 3 installs

  Scenario: An advisory database that fails to download is downloaded again
    Given a copy of this repo with a Cargo.toml, whose advisory database fails to download once
    When scripts/check/audit.sh runs in the copy
    Then it passes, after downloading the database again and auditing without a download
