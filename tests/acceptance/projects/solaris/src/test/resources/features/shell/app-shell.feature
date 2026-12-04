@web
Feature: The web app shell
  The frame around every web page (WBS-16.3, design W-SYSTEM-05): deep links and reloads open the
  right page, the logo leads to the landing page or Home, the header with the search box and the
  account corner is on every page, and the browser's own navigation works. Needs the app running
  (yarn dev in the dev container, http://localhost:8080) and the seeded demo data (yarn db:reset).
  The suspended screen and the inside of the search box and the account menu are covered elsewhere.

  # ---- 1. Deep links and reloads (Caddy serves index.html for every app address) ----

  @WBS-16.3
  Scenario: A guest opens a film page from a link and reloads it
    Given I open "${shell.filmPath}"
    Then I should be on "ShellFilmPage" page
    # A reload is a fresh request for the same address, like opening the link again.
    When I open "${shell.filmPath}"
    Then I should be on "ShellFilmPage" page
    And I verify page for following items
      | AppShell.LOGO   |
      | AppShell.LOG_IN |

  @WBS-16.3
  Scenario: A member opens their cinema from a link and stays logged in after a reload
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "${shell.ownCinemaPath}"
    Then I should be on "ShellMyCinemaPage" page
    When I open "${shell.ownCinemaPath}"
    Then I should be on "ShellMyCinemaPage" page
    And I verify page for following items
      | USERNAME           |
      | AppShell.USER_MENU |

  # ---- 2. The logo ----

  @WBS-16.3
  Scenario Outline: The logo takes a guest from the <screen> back to the landing page
    Given I open "<address>"
    Then I should be on "<page>" page
    When I tap on "AppShell.LOGO"
    Then I should be on "WelcomePage" page

    Examples:
      | screen         | page            | address              |
      | film page      | ShellFilmPage   | ${shell.filmPath}    |
      | search results | ShellSearchPage | ${shell.searchPath}  |
      | Log in page    | LogInPage       | /login               |

  @WBS-16.3
  Scenario Outline: The logo takes a member from the <screen> back to Home
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "<address>"
    Then I should be on "<page>" page
    When I tap on "AppShell.LOGO"
    Then I should be on "HomePage" page

    Examples:
      | screen           | page              | address                |
      | film page        | ShellFilmPage     | ${shell.filmPath}      |
      | own cinema       | ShellMyCinemaPage | ${shell.ownCinemaPath} |
      | account settings | AccountPage       | /settings/account      |
      | search results   | ShellSearchPage   | ${shell.searchPath}    |

  # ---- 3. The header on every page ----

  @WBS-16.3
  Scenario Outline: The header with the search box and the account menu is on the <screen>
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "<address>"
    Then I should be on "<page>" page
    And I verify page for following items
      | AppShell.LOGO      |
      | AppShell.SEARCH    |
      | AppShell.USER_MENU |

    Examples:
      | screen           | page              | address                |
      | film page        | ShellFilmPage     | ${shell.filmPath}      |
      | own cinema       | ShellMyCinemaPage | ${shell.ownCinemaPath} |
      | account settings | AccountPage       | /settings/account      |
      | search results   | ShellSearchPage   | ${shell.searchPath}    |

  # ---- 7. Guest and member header ----
  # The framework has no step that checks an element is absent, so the scenario checks what is
  # shown (Log in for a guest, the account menu for a member), not what is hidden.

  @WBS-16.3
  Scenario: The header shows Log in to a guest, the account menu to a member, and Log in again after logging out
    Given I open "/"
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | AppShell.LOG_IN         |
      | AppShell.CREATE_ACCOUNT |
    When I tap on "AppShell.LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | AppShell.USER_MENU |
    When I tap on "AppShell.USER_MENU"
    And I tap on "AppShell.LOG_OUT"
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | AppShell.LOG_IN         |
      | AppShell.CREATE_ACCOUNT |

  # ---- 5. Skip link: NOT AUTOMATED YET ----
  # Missing framework step: there is no step that presses a key (Tab, Enter) on the page, and none
  # that checks which element has keyboard focus. The scenario is kept as a comment so the dry run
  # (CI) stays green; enable it once framework-core has steps like the ones below.
  #
  # @WBS-16.3
  # Scenario: The first Tab shows "Skip to content" and Enter moves to the page content
  #   Given I open "${shell.filmPath}"
  #   Then I should be on "ShellFilmPage" page
  #   When I press "Tab"
  #   Then I verify page for following items
  #     | AppShell.SKIP_TO_CONTENT |
  #   When I press "Enter"
  #   Then "AppShell.CONTENT" should have the keyboard focus

  # ---- 6. Browser back and forward: NOT AUTOMATED YET ----
  # Missing framework step: there is no step for the browser's Back and Forward buttons
  # (WebDriver navigate().back() / forward()). Kept as a comment so the dry run stays green.
  #
  # @WBS-16.3
  # Scenario: Back and Forward move between Home, a film page and a cinema
  #   Given I open "/login"
  #   Then I should be on "LogInPage" page
  #   When I send "${login.email}" to "EMAIL"
  #   And I send "${login.password}" to "PASSWORD"
  #   And I tap on "LOG_IN"
  #   Then I should be on "HomePage" page
  #   When I open "${shell.filmPath}"
  #   Then I should be on "ShellFilmPage" page
  #   When I open "${shell.ownCinemaPath}"
  #   Then I should be on "ShellMyCinemaPage" page
  #   When I go back in the browser
  #   Then I should be on "ShellFilmPage" page
  #   When I go back in the browser
  #   Then I should be on "HomePage" page
  #   When I go forward in the browser
  #   Then I should be on "ShellFilmPage" page
  #   When I go forward in the browser
  #   Then I should be on "ShellMyCinemaPage" page
