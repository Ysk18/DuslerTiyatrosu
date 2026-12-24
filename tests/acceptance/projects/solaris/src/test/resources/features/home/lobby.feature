@web @smoke
Feature: The lobby
  Home (W-HOME-01) is for logged-in users; guests at "/" get the landing page instead. Home shows
  the For you shelf, read from the database through the API (it no longer has a health line,
  UI-009). Needs the app running (yarn dev in the dev container, http://localhost:8080) and
  the seeded demo users (yarn db:reset).

  Scenario: After logging in, Home shows the For you shelf
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | FOR_YOU |
