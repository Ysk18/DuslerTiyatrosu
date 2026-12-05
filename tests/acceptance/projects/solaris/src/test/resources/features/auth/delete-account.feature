Feature: Delete account
  A logged-in user deletes their account in the account settings after confirming with their
  password; a wrong password deletes nothing. Deleting is immediate: the user lands on Welcome (the
  web landing page) and the account can no longer log in (FR-01.19; the delete sheet of M-ACCOUNT-01
  in the app, W-ACCOUNT-01.delete-dialog on the web).

  A new account cannot be used here: it can only log in after the link in its verification e-mail
  is opened, and a scenario cannot read e-mail. So each platform deletes its own seeded demo account
  (yarn db:reset): demo24 on the web, demo23 in the app. After a run that deleted it, run
  yarn db:reset before the next one. In the app each scenario needs a fresh app (logged out).

  @web @FR-01.19
  Scenario: A wrong password deletes nothing
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo24@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "DELETE_ACCOUNT"
    Then I should be on "DeleteAccountSheet" page
    When I send "${login.wrongPassword}" to "CONFIRMATION"
    And I tap on "DELETE"
    Then I verify page for following items
      | CONFIRMATION_ERROR |

  @web @FR-01.19
  Scenario: A deleted account lands on the landing page and cannot log in again
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo24@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "DELETE_ACCOUNT"
    Then I should be on "DeleteAccountSheet" page
    When I send "${login.password}" to "CONFIRMATION"
    And I tap on "DELETE"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo24@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I verify page for following items
      | PASSWORD_ERROR |

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.19
  Scenario: A wrong password deletes nothing in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo23@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "DELETE_ACCOUNT"
    Then I should be on "DeleteAccountSheet" page
    When I send "${login.wrongPassword}" to "CONFIRMATION"
    And I tap on "DELETE"
    Then I verify page for following items
      | CONFIRMATION_ERROR |
    When I tap on "CANCEL"
    Then I should be on "AccountPage" page

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.19
  Scenario: A deleted account returns to Welcome and cannot log in again
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo23@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "DELETE_ACCOUNT"
    Then I should be on "DeleteAccountSheet" page
    When I send "${login.password}" to "CONFIRMATION"
    And I tap on "DELETE"
    Then I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo23@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I verify page for following items
      | PASSWORD_ERROR |
