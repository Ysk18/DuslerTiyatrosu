@web
Feature: Page not found
  An address that matches no page shows "Page not found" with a way back to the lobby.

  Scenario: An unknown address leads back to the lobby
    Given I open "/this-screening-does-not-exist"
    Then I should be on "NotFoundPage" page
    When I tap on "BACK"
    Then I should be on "HomePage" page
