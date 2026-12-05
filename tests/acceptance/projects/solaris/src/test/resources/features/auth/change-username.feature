Feature: Change username
  A logged-in user changes their username in the account settings under the sign-up rules: a name
  that breaks them is explained, a free one is saved (FR-01.14, FR-01.3; M-ACCOUNT-02 in the app, a
  dialog of W-ACCOUNT-01 on the web). Each platform uses its own seeded demo account (yarn
  db:reset): demo20 on the web, demo19 in the app. The success scenarios rename the account and
  name it back, which counts two of the five changes a day the API allows (a restart of the API or
  yarn db:reset clears the count). In the app each scenario needs a fresh app (logged out).

  @web @FR-01.14
  Scenario: A username that breaks the rules is explained
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo20@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "${signup.badUsername}" to "USERNAME"
    And I tap on "SAVE"
    Then I verify page for following items
      | USERNAME_ERROR |

  @web @FR-01.14
  Scenario: A free username is saved, and the old one is taken back
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "demo20@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "acceptance_renamed_web" to "USERNAME"
    And I tap on "SAVE"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | TOAST |
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "demo20" to "USERNAME"
    And I tap on "SAVE"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | TOAST    |
      | USERNAME |

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.14
  Scenario: A username that breaks the rules is explained in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo19@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "${signup.badUsername}" to "USERNAME"
    And I tap on "SAVE"
    Then I verify page for following items
      | USERNAME_ERROR |

  # Needs SettingsPage.ACCOUNT (#147's SettingsPage) and the app ids of AccountPage (#151's AccountPage).
  @android @ios @pending @FR-01.14
  Scenario: A free username is saved in the app, and the old one is taken back
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo19@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "ACCOUNT"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "acceptance_renamed_app" to "USERNAME"
    And I tap on "SAVE"
    Then I should be on "AccountPage" page
    When I tap on "CHANGE_USERNAME"
    Then I should be on "ChangeUsernamePage" page
    When I send "demo19" to "USERNAME"
    And I tap on "SAVE"
    Then I should be on "AccountPage" page
