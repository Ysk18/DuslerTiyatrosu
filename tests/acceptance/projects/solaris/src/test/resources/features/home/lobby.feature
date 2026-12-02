@web @smoke
Feature: The lobby
  The web app opens on the lobby, which shows whether the API and its database answer.
  Needs the app running (yarn dev in the dev container, http://localhost:8080).

  Scenario: The lobby shows that the API is up
    Given I open "/"
    Then I should be on "HomePage" page
    And I verify page for following items
      | API_STATUS |
