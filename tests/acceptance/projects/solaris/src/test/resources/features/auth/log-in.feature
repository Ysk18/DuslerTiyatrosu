Feature: Log in
  A verified user logs in with their e-mail and password and lands on Home (FR-01.7; M-AUTH-04 in
  the app, W-AUTH-02 on the web); a wrong password is refused without saying which part was wrong.
  Uses the seeded demo users (yarn db:reset). In the app each scenario needs a fresh app (logged
  out): log in last.

  @android @ios @FR-01.7
  Scenario: A wrong password is refused without saying which part was wrong
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.wrongPassword}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I verify page for following items
      | PASSWORD_ERROR |

  @android @ios @smoke @FR-01.7
  Scenario: A verified user logs in and sees Home
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page

  @web @smoke @FR-01.7
  Scenario: A verified user logs in and lands on Home
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page

  @web @FR-01.7
  Scenario: A wrong password is refused
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.wrongPassword}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I verify page for following items
      | PASSWORD_ERROR |

  @web @FR-01.17
  Scenario: The landing page leads to Log in
    Given I open "/"
    Then I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
