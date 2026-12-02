@android @ios @FR-01.7
Feature: Log in
  A user with a verified account logs in with e-mail and password and lands on Home (FR-01.7,
  M-AUTH-04). A wrong password gets one message that does not tell which part was wrong. Uses the
  seeded demo account (yarn db:reset). Each scenario needs a fresh app (logged out): log in last.

  Scenario: A wrong password is refused without saying which part was wrong
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "not-the-password" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I verify page for following items
      | PASSWORD_ERROR |

  @smoke
  Scenario: A verified user logs in and sees Home
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
