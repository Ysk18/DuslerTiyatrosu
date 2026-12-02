@web
Feature: Account settings
  The account page needs a logged-in user; a guest who opens it logs in first and comes back
  (FR-01.11). Uses a seeded demo user (yarn db:reset); nothing here changes the account.

  @FR-01.11
  Scenario: A guest who opens the account page logs in and lands back on it
    Given I open "/settings/account"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL              |
      | USERNAME           |
      | CHANGE_PASSWORD    |
      | LOG_OUT_EVERYWHERE |
      | DELETE_ACCOUNT     |

  @FR-01.11
  Scenario: Log out returns to the landing page
    Given I open "/settings/account"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
