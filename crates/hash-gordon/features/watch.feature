Feature: Watching a download folder

  Scenario: A finished download is checked and recorded
    Given a download app.bin holding "gordon"
    And a download list naming app.bin as holding "gordon"
    When the folder is scanned
    Then app.bin is recorded as MATCHES

  Scenario: A download still in progress is left alone
    Given a download app.bin holding "gor"
    And a download app.bin.part holding "don"
    When the folder is scanned
    Then app.bin is not recorded
    And the desktop is told nothing

  Scenario: A tampered download is recorded as failed
    Given a download app.bin holding "ming"
    And a download list naming app.bin as holding "gordon"
    When the folder is scanned
    Then app.bin is recorded as FAILED
    And the desktop is told about app.bin

  Scenario: A checked download is not checked again until it changes
    Given a download app.bin holding "gordon"
    And the folder is scanned
    When the folder is scanned
    Then app.bin was recorded 1 times
    Given a download app.bin holding "substituted"
    When the folder is scanned
    Then app.bin is recorded as FAILED
    And app.bin was recorded 2 times

  Scenario: Watching starts at login only after being asked
    When watching is turned on at login
    Then the startup entry runs the background app

  Scenario: A watcher that cannot start says so on the desktop
    When the folder is scanned before it exists
    Then the desktop is told about folder
