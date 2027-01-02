Feature: The right-click menu of the file manager

  Scenario: Scanning one file records it and tells the desktop the answer
    Given a download app.bin holding "gordon"
    And a download list naming app.bin as holding "gordon"
    When app.bin is scanned from the menu
    Then app.bin is recorded as MATCHES
    And the desktop is told the answer MATCHES for app.bin

  Scenario: Scanning a folder checks everything in it
    Given a download deep/app.bin holding "gordon"
    And a download other.bin holding "ming"
    When the folder is scanned from the menu
    Then app.bin is recorded as UNVERIFIED
    And other.bin is recorded as UNVERIFIED

  Scenario: Scanning a tampered file fails it
    Given a download app.bin holding "ming"
    And a download list naming app.bin as holding "gordon"
    When app.bin is scanned from the menu
    Then app.bin is recorded as FAILED
    And the desktop is told about app.bin

  Scenario: Adding a folder keeps the downloads folder watched
    Given a folder extra to watch
    When extra is added to the watched folders from the menu
    Then the watched folders are Downloads and extra

  Scenario: The menu offers both in the file managers
    When the right-click menu is installed
    Then every file manager can scan and add
    When the right-click menu is removed
    Then no menu entry is left
