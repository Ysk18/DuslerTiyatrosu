Feature: Change password
  A logged-in user changes their password in the account settings after entering the current one;
  a wrong current password is refused (FR-01.13; M-ACCOUNT-03 in the app, the W-ACCOUNT-02 dialog on
  the web). Each platform uses its own seeded demo account (yarn db:reset), so the runs do not
  change each other's password: demo22 on the web, demo21 in the app. The success scenarios change
  the password to the sign-up test password and then back to the demo password; if one stops
  half-way, run yarn db:reset. In the app each scenario needs a fresh app (logged out).

  @web @FR-01.13
  Scenario: A wrong current password is refused
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo22@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${login.wrongPassword}" to "CURRENT_PASSWORD"
    And I send "${signup.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I verify page for following items
      | CURRENT_PASSWORD_ERROR |

  @web @FR-01.13 @FR-01.17
  Scenario: A new password that is too short is explained
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo22@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${login.password}" to "CURRENT_PASSWORD"
    And I send "${signup.shortPassword}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I verify page for following items
      | NEW_PASSWORD_ERROR |

  @web @FR-01.13
  Scenario: The new password works for the next login, and the old one is changed back
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo22@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${login.password}" to "CURRENT_PASSWORD"
    And I send "${signup.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I verify page for following items
      | AccountPage.TOAST |
    When I tap on "AccountPage.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo22@solaris.test" to "EMAIL"
    And I send "${signup.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${signup.password}" to "CURRENT_PASSWORD"
    And I send "${login.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I verify page for following items
      | AccountPage.TOAST |
    When I tap on "AccountPage.LOG_OUT"
    Then I should be on "WelcomePage" page

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.13
  Scenario: A wrong current password is refused in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo21@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${login.wrongPassword}" to "CURRENT_PASSWORD"
    And I send "${signup.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I verify page for following items
      | CURRENT_PASSWORD_ERROR |

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.13
  Scenario: The password is changed in the app and changed back
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo21@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${login.password}" to "CURRENT_PASSWORD"
    And I send "${signup.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_PASSWORD"
    Then I should be on "ChangePasswordPage" page
    When I send "${signup.password}" to "CURRENT_PASSWORD"
    And I send "${login.password}" to "NEW_PASSWORD"
    And I tap on "CHANGE_PASSWORD"
    Then I should be on "AccountPage" page
