Feature: Verifying a download from the command line

  Scenario: A checksum list beside the file is found but is only a match
    Given a file app.bin holding "gordon"
    And a SHA256SUMS listing app.bin as holding "gordon"
    When app.bin is verified
    Then it exits 2 and says MATCHES

  Scenario: Unsigned sources that agree still do not verify
    Given a file app.bin holding "gordon"
    And a SHA256SUMS listing app.bin as holding "gordon"
    When app.bin is verified expecting the hash of "gordon"
    Then it exits 2 and says CORROBORATED

  Scenario: A tampered file fails and is not remembered
    Given a file app.bin holding "ming"
    And a SHA256SUMS listing app.bin as holding "gordon"
    When app.bin is verified against SHA256SUMS
    Then it exits 1 and says FAILED
    And there is no history

  Scenario: A file with no checksum is unverified
    Given a file app.bin holding "gordon"
    When app.bin is verified
    Then it exits 2 and says UNVERIFIED

  Scenario: A silently replaced file fails until the change is accepted
    Given a file app.bin holding "gordon"
    And app.bin is verified
    And a file app.bin holding "ming"
    When app.bin is verified
    Then it exits 1 and says FAILED
    When app.bin is verified accepting the change
    Then it exits 2 and says UNVERIFIED
    And the accepted change is logged
    When app.bin is verified
    Then it exits 2 and says UNVERIFIED

  Scenario: A damaged history is an error, never a fresh start
    Given a file app.bin holding "gordon"
    And a damaged history
    When app.bin is verified
    Then it exits 3 and says ERROR
    And the damaged history is left as it was

  Scenario: An unknown option is an error
    Given a file app.bin holding "gordon"
    When app.bin is verified with --frobnicate
    Then it exits 3 and says ERROR

  Scenario: A file signed by the publisher is verified
    Given a file app.bin holding "gordon"
    When app.bin is verified with the signature gordon.minisig and key publisher.pub
    Then it exits 0 and says VERIFIED

  Scenario: A tampered file does not carry the publisher's signature
    Given a file app.bin holding "ming"
    When app.bin is verified with the signature gordon.minisig and key publisher.pub
    Then it exits 1 and says FAILED
    And there is no history

  Scenario: A signature from another key is refused
    Given a file app.bin holding "gordon"
    When app.bin is verified with the signature gordon.minisig and key other.pub
    Then it exits 1 and says FAILED

  Scenario: A signed checksum list verifies the file it names
    Given a file app.bin holding "gordon"
    When app.bin is verified against the signed SHA256SUMS
    Then it exits 0 and says VERIFIED

  Scenario: A checksum list altered after signing is refused
    Given a file app.bin holding "ming"
    And a SHA256SUMS listing app.bin as holding "ming"
    When app.bin is verified against the signed SHA256SUMS
    Then it exits 1 and says FAILED

  Scenario: A key finds the signature beside the file
    Given a file app.bin holding "gordon"
    And the publisher's signature is beside app.bin
    When app.bin is verified with the key publisher.pub
    Then it exits 0 and says VERIFIED

  Scenario: A password in the download address is refused and never shown
    Given a file app.bin holding "gordon"
    When app.bin is verified online from https://user:secret@example.org/app.bin
    Then it exits 3 and says ERROR
    And "secret" is not shown
