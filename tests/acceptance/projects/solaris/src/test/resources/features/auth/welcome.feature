@smoke
Feature: Welcome
  A logged-out user starts on the Welcome screen of the app, or on the landing page at the root
  address of the web (W-AUTH-01), which offer to create an account or to log in (FR-01.17).

  @android @ios
  Scenario: A new user sees the Welcome screen
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | CREATE_ACCOUNT |
      | LOG_IN         |

  @web
  Scenario: A guest at the root address sees the landing page, not Home
    Given I open "/"
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | CREATE_ACCOUNT |
      | LOG_IN         |
