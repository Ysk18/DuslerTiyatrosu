@web
Feature: Page not found
  An address that matches no page shows "Page not found" with a way back to the lobby.

  # "Back to the lobby" opens "/", which a guest sees as the landing page (Home needs a login).
  Scenario: An unknown address leads a guest back to the landing page
    Given I open "/this-screening-does-not-exist"
    Then I should be on "NotFoundPage" page
    When I tap on "BACK"
    Then I should be on "WelcomePage" page

  @WBS-16.3
  Scenario: The page-not-found message is shown inside the app shell and its header still works
    Given I open "/this-screening-does-not-exist"
    Then I should be on "NotFoundPage" page
    And I verify page for following items
      | AppShell.LOGO   |
      | AppShell.SEARCH |
      | AppShell.LOG_IN |
    When I tap on "AppShell.LOGO"
    Then I should be on "WelcomePage" page
    When I open "/this-screening-does-not-exist"
    Then I should be on "NotFoundPage" page
    When I tap on "AppShell.LOG_IN"
    Then I should be on "LogInPage" page
