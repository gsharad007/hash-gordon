Feature: Judging a download

  Scenario: A file that matches the checksum the user brought
    Given a download holding "gordon"
    And a checksum list naming the same bytes
    When it is judged
    Then the verdict is a match with what was brought

  Scenario: A file that differs from its published checksum fails
    Given a download holding "ming"
    And a checksum list naming the bytes "gordon"
    When it is judged
    Then the verdict is a checksum mismatch

  Scenario: A file with nothing to compare against is unverified
    Given a download holding "gordon"
    When it is judged
    Then the verdict is unverified, seen for the first time

  Scenario: A file unchanged since last time is still unverified
    Given a download holding "gordon"
    And it was seen before with the same bytes
    When it is judged
    Then the verdict is unverified, unchanged since it was last seen

  Scenario: A changed file that is accepted starts afresh
    Given a download holding "ming"
    And it was seen before holding "gordon"
    And that change is accepted
    When it is judged
    Then the verdict is unverified, seen for the first time

  Scenario: A changed file fails even when its checksum list agrees
    Given a download holding "ming"
    And a checksum list naming the same bytes
    And it was seen before holding "gordon"
    When it is judged
    Then the verdict is changed since it was last seen
