@android @ios @FR-02.7
Feature: Blocked users
  A user finds the people they blocked in Settings and can unblock them (FR-02.7, M-SAFETY-03).
  The seeded demo account (yarn db:reset) blocked no one, so the list says "You haven't blocked anyone." Needs a fresh app
  (logged out).

  Scenario: Someone who blocked no one sees where blocking lives
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "BLOCKED_USERS"
    Then I should be on "BlockedUsersPage" page
    And I verify page for following items
      | EMPTY |
