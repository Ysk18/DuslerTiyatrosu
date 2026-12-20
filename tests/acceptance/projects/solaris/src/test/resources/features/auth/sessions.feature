Feature: Sessions
  A user can log out of every device at once: every session ends, this one included, and the next
  visit asks to log in again (FR-01.11; M-ACCOUNT-01 in the app, W-ACCOUNT-01 on the web). Afterwards
  the web shows Welcome and the app Log in, with no "You've been logged out" banner (design
  M-ACCOUNT-01.log-out-of-all-devices). The app keeps the user logged in between app starts
  (FR-01.18). Each platform uses its own seeded demo account (yarn db:reset) for logging out
  everywhere: demo18 on the web, demo17 in the app. In the app each scenario needs a fresh app
  (logged out).

  @web @FR-01.11
  Scenario: Log out of all devices ends this browser's session too
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo18@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT_EVERYWHERE"
    Then I should be on "LogOutEverywhereSheet" page
    When I tap on "CONFIRM"
    Then I should be on "WelcomePage" page
    When I open "/settings/account"
    Then I should be on "LogInPage" page

  @android @ios @FR-01.11
  Scenario: Log out of all devices in the app returns to Log in without a banner
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo17@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT_EVERYWHERE"
    Then I should be on "LogOutEverywhereSheet" page
    When I tap on "CONFIRM"
    Then I should be on "LogInPage" page
    And "SESSION_EXPIRED" should not be visible
    When I restart the app
    Then I should be on "WelcomePage" page

  @android @ios @FR-01.18
  Scenario: The app keeps the user logged in after a restart
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I restart the app
    Then I should be on "HomePage" page
