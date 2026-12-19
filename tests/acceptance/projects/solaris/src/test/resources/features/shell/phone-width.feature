@web @NFR-18 @phone-width
Feature: The web app shell at phone width
  NFR-18: the web app works on screens from 360 px wide. The framework sets the browser size per
  run, not per scenario, so run these at phone width:
  ./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.windowSize=390x844 -Dcucumber.filter.tags=@phone-width
  At the default desktop size they still pass and only show that these elements are there.
  Below 1024 px the shell is the app's (design W-SYSTEM-05): each element is on its own page only.
  Not covered: that the page does not scroll sideways (the framework has no step that reads the
  page width); check it by hand or with Lighthouse.

  Scenario: At phone width a guest sees the logo and Log in, and the search box on the search page
    Given I open "${shell.filmPath}"
    Then I should be on "ShellFilmPage" page
    And I verify page for following items
      | AppShell.LOGO   |
      | AppShell.LOG_IN |
    When I open "${shell.searchPath}"
    Then I should be on "ShellSearchPage" page
    And I verify page for following items
      | AppShell.SEARCH |
      | AppShell.LOG_IN |

  Scenario: At phone width a member has the logo on Home, the search box on Search and the menu on My cinema
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | AppShell.LOGO |
    When I open "${shell.searchPath}"
    Then I should be on "ShellSearchPage" page
    And I verify page for following items
      | AppShell.SEARCH |
    When I open "${shell.ownCinemaPath}"
    Then I should be on "ShellMyCinemaPage" page
    And I verify page for following items
      | AppShell.USER_MENU |
