Feature: Landing Dependabot updates
  The weekly updates workflow lands each Dependabot update that passes the full checks as the
  owner's commit, closes its pull request and deletes its branch, which Dependabot leaves behind
  when someone else closes the pull request.

  Scenario: A landed update's pull request is closed and its branch deleted
    Given a copy of this repo with an update taken from pull request 7 on dependabot/pip/tools-1
    When scripts/land-updates.sh lands it
    Then the default branch has the update
    And pull request 7 is closed and dependabot/pip/tools-1 is deleted
    And CI is started on the default branch

  Scenario: A branch already gone does not stop the landing
    Given a copy of this repo with an update taken from pull request 7 on dependabot/pip/tools-1
    And dependabot/pip/tools-1 is already deleted
    When scripts/land-updates.sh lands it
    Then the default branch has the update
    And it says dependabot/pip/tools-1 is left to delete by hand
    And CI is started on the default branch
