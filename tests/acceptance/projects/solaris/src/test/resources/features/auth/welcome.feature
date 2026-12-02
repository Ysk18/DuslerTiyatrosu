@android @ios @smoke
Feature: Welcome
  A logged-out user starts on the Welcome screen of the app, which offers to create an account
  or to log in (FR-01.17). The web landing page (W-AUTH-01) is not built yet; once it is,
  add the web tag to this feature too.

  Scenario: A new user sees the Welcome screen
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | CREATE_ACCOUNT |
      | LOG_IN         |
