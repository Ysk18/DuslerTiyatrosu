Feature: For you
  Home shows the films the recommender predicts a user will like, with enough ratings; with too few,
  it shows the popular films and how many more ratings make it personal (FR-10.1, FR-10.4; M-HOME-01
  in the app, W-HOME-01 on the web). On the web a new account reads that in the first step of its
  welcome, "Rate 10 films", instead of on the shelf. Uses seeded demo accounts (yarn db:reset): ada,
  who has rated enough films, and the Admin, who has rated none. Nothing here changes an account. In
  the app each scenario needs a fresh app (logged out).

  @web @FR-10.1
  Scenario: A user with enough ratings gets For you on Home
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${twins.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | FOR_YOU |
    And "FOR_YOU_HINT" should not be visible

  @android @ios @FR-10.1
  Scenario: A user with enough ratings gets For you on Home in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${twins.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | FOR_YOU |
    And "FOR_YOU_HINT" should not be visible

  @web @FR-10.1 @FR-10.4
  Scenario: A user with too few ratings gets the popular films and a hint
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${twins.noRatingsEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | FOR_YOU            |
      | WELCOME_RATE_FILMS |

  @android @ios @FR-10.1 @FR-10.4
  Scenario: A user with too few ratings gets the popular films and a hint in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${twins.noRatingsEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I scroll to "FOR_YOU_HINT"
    Then I verify page for following items
      | FOR_YOU      |
      | FOR_YOU_HINT |
