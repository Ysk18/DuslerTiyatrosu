Feature: Name and bio
  The owner changes their display name (1–50 characters) and bio (at most 300) from their cinema;
  the lobby shows the new texts, and leaving with unsaved changes asks first (FR-07.3). Web: the
  dialog of My cinema (#165). App: its own screen M-PROFILE-04, pending until #164 is merged.
  Uses seeded demo users (yarn db:reset); the saved name and bio stay on the account, and a second
  run saves the same texts again. In the app each scenario needs a fresh app (logged out).
  Pending scenarios are skipped by default; run them with -Dcucumber.filter.tags="@pending".

  @web @FR-07.3
  Scenario: The owner saves a new display name and bio and the lobby shows them
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_ABOUT"
    Then I should be on "AboutEditorPage" page
    When I send "${profile.displayName}" to "NAME"
    And I send "${profile.bio}" to "BIO"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | NAME     |
      | USERNAME |
      | BIO      |

  @web @FR-07.3
  Scenario: Leaving the editor with unsaved changes asks before discarding them
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_ABOUT"
    Then I should be on "AboutEditorPage" page
    When I send "${profile.changedName}" to "NAME"
    And I tap on "CANCEL"
    Then I verify page for following items
      | DISCARD_DIALOG |
      | KEEP_EDITING   |
      | DISCARD        |
    When I tap on "KEEP_EDITING"
    Then I should be on "AboutEditorPage" page
    When I tap on "CANCEL"
    And I tap on "DISCARD"
    Then I should be on "MyCinemaPage" page

  # Pending: the app's name and bio editor (M-PROFILE-04) comes with #164 (open).
  @android @ios @pending @FR-07.3
  Scenario: The owner saves a new display name and bio in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_ABOUT"
    Then I should be on "AboutEditorPage" page
    When I send "${profile.displayName}" to "NAME"
    And I send "${profile.bio}" to "BIO"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | NAME     |
      | USERNAME |
      | BIO      |

  # Pending: the app's name and bio editor (M-PROFILE-04) comes with #164 (open).
  @android @ios @pending @FR-07.3
  Scenario: Leaving the app's editor with unsaved changes asks before discarding them
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_ABOUT"
    Then I should be on "AboutEditorPage" page
    When I send "${profile.changedName}" to "NAME"
    And I tap on "CANCEL"
    Then I verify page for following items
      | DISCARD_DIALOG |
    When I tap on "KEEP_EDITING"
    Then I should be on "AboutEditorPage" page
    When I tap on "CANCEL"
    And I tap on "DISCARD"
    Then I should be on "MyCinemaPage" page
