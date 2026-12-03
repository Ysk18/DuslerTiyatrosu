@web @smoke
Feature: The lobby
  Home (W-HOME-01) is for logged-in users; guests at "/" get the landing page instead. The lobby
  shows whether the API and its database answer. Needs the app running (yarn dev in the dev
  container, http://localhost:8080) and the seeded demo users (yarn db:reset).

  Scenario: After logging in, the lobby shows that the API is up
    Given I open "/login"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | API_STATUS |
