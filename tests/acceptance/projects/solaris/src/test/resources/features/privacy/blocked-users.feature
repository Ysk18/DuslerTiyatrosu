Feature: Blocked users
  A logged-in user finds the people they blocked in Settings and can unblock them (FR-02.7).
  The seeded demo account (yarn db:reset) blocked no one, so the app's list says "You haven't
  blocked anyone." The app scenario needs a fresh app (logged out).

  @web @FR-02.7
  Scenario: A guest who opens Blocked users logs in and lands back on it
    Given I open "/settings/blocked"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "BlockedUsersPage" page

  # Needs #147: the app's Profile tab (HomePage.PROFILE_TAB) and SettingsPage.
  @android @ios @pending @FR-02.7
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
