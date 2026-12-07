@web @NFR-18 @phone-width
Feature: The web app shell at phone width
  NFR-18: the web app works on screens from 360 px wide. The framework sets the browser size per
  run, not per scenario, so run these at phone width:
  ./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.windowSize=390x844 -Dcucumber.filter.tags=@phone-width
  At the default desktop size they still pass and only show that the header is complete.
  Not covered: that the page does not scroll sideways (the framework has no step that reads the
  page width); check it by hand or with Lighthouse.

  Scenario: At phone width a guest sees the whole header
    Given I open "${shell.filmPath}"
    Then I should be on "ShellFilmPage" page
    And I verify page for following items
      | AppShell.LOGO           |
      | AppShell.SEARCH         |
      | AppShell.LOG_IN         |
      | AppShell.CREATE_ACCOUNT |

  Scenario: At phone width a member sees the whole header
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "${shell.ownCinemaPath}"
    Then I should be on "ShellMyCinemaPage" page
    And I verify page for following items
      | AppShell.LOGO      |
      | AppShell.SEARCH    |
      | AppShell.USER_MENU |
