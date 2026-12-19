@web @NFR-18 @phone-width
Feature: The web app shell at phone width
  NFR-18: the web app works on screens from 360 px wide. The framework sets the browser size per
  run, not per scenario, so these run only at phone width and are skipped by default:
  ./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.windowSize=390x844 -Dcucumber.filter.tags=@phone-width
  At phone width the header has no search field: a guest gets Search and Coming soon as icons
  (RR-003) and no Create account, a member gets the app bar with the account menu (Shell.test.tsx
  checks the same).
  Not covered: that the page does not scroll sideways (the framework has no step that reads the
  page width); check it by hand or with Lighthouse.

  Scenario: At phone width a guest sees the phone header
    Given I open "${shell.filmPath}"
    Then I should be on "ShellFilmPage" page
    And I verify page for following items
      | AppShell.LOGO              |
      | AppShell.PHONE_SEARCH      |
      | AppShell.PHONE_COMING_SOON |
      | AppShell.LOG_IN            |

  Scenario: At phone width a member sees the phone header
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
      | AppShell.USER_MENU |
