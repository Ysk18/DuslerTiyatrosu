Feature: Block and report
  A user blocks another user from the ⋯ menu of their cinema: from then on the blocker gets "not
  found" for the blocked user's cinema, and finds them in Settings → Blocked users, where unblocking
  restores the cinema (FR-02.6, FR-02.7). A user reports a user or a piece of content with a reason
  and an optional comment and gets a confirmation (FR-02.8). Uses seeded demo accounts (yarn
  db:reset): demo16 blocks demo15, demo13 reports demo14, demo11 reports a list of demo12. Every
  scenario undoes what it did (unblock, delete the list); the reports stay in the moderator queue.

  No app scenario yet: the app's block and report sheets (#147) open from SafetyMenuButton, which no
  screen shows yet, and the app has no way to open another user's cinema without seeded reviews or
  lists. When the ⋯ of M-PROFILE-01 exists, the web scenarios below apply to the app as well.

  # The web cinema page has no ⋯ menu yet: BlockDialog (W-SAFETY-02) exists but nothing opens it.
  # Needs #171 (VisitedCinemaPage, CinemaNotFoundPage, whose web id is still empty) and VisitedCinemaPage.MORE/.BLOCK.
  @web @pending @FR-02.6 @FR-02.7
  Scenario: A blocked user's cinema is "not found" until they are unblocked
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo16@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/demo15"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "MORE"
    And I tap on "BLOCK"
    Then I should be on "BlockSheet" page
    When I tap on "BLOCK"
    And I open "/u/demo15"
    Then I should be on "CinemaNotFoundPage" page
    When I open "/settings/blocked"
    Then I should be on "BlockedUsersPage" page
    When I tap on "UNBLOCK"
    And I tap on "CONFIRM_UNBLOCK"
    Then I verify page for following items
      | EMPTY |
    When I open "/u/demo15"
    Then I should be on "VisitedCinemaPage" page

  # The web cinema page has no ⋯ menu yet: ReportDialog (W-SAFETY-03) opens only from a review or a list.
  # Needs #171 (VisitedCinemaPage) and VisitedCinemaPage.MORE/.REPORT.
  @web @pending @FR-02.8
  Scenario: A user is reported from their cinema with a reason and a comment
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo13@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/demo14"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "MORE"
    And I tap on "REPORT"
    Then I should be on "ReportSheet" page
    When I tap on "REASON_SPAM"
    And I send "Acceptance check: please ignore this report." to "COMMENT"
    And I tap on "SEND"
    Then I verify page for following items
      | THANKS     |
      | ALSO_BLOCK |
    When I tap on "DONE"
    Then I should be on "VisitedCinemaPage" page

  # Needs #171: the list pages (MyCinemaPage, ListEditorPage, ListPage with REPORT, VisitedCinemaPage,
  # HeaderMenu), where MyCinemaPage.NEW_LIST still has no web id. The report dialog is on develop.
  @web @pending @FR-02.8
  Scenario: A list is reported with a reason and the report is confirmed
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo12@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/demo12?tab=lists"
    Then I should be on "MyCinemaPage" page
    When I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "Acceptance check: a list to report" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo11@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/demo12?tab=lists"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "FIRST_LIST"
    Then I should be on "ListPage" page
    When I tap on "REPORT"
    Then I should be on "ReportSheet" page
    When I tap on "REASON_OTHER"
    And I send "Acceptance check: please ignore this report." to "COMMENT"
    And I tap on "SEND"
    Then I verify page for following items
      | THANKS |
    When I tap on "DONE"
    And I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo12@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/demo12?tab=lists"
    Then I should be on "MyCinemaPage" page
    When I tap on "FIRST_LIST"
    Then I should be on "ListPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page
