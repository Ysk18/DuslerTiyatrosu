Feature: Custom lists
  The owner creates a list with a title (1–100 characters) and an optional description, adds and
  removes films, changes their order, edits the texts and deletes the list (FR-07.7), on the web and
  in the app (FR-07.9). A signed-in visitor opens someone else's list from their cinema (FR-07.8).
  Uses the seeded films Inception and Interstellar and seeded demo users (yarn db:reset). Every
  scenario deletes the list it created. In the app each scenario needs a fresh app (logged out).

  @web @FR-07.7
  Scenario: The owner creates a list and deletes it
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I send "${profile.listDescription}" to "DESCRIPTION"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @web @FR-07.7
  Scenario: The owner adds films to a list, reorders them and removes one
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "ADD_FILMS"
    And I send "${profile.filmInception}" to "SEARCH_FIELD"
    And I tap on "RESULT_INCEPTION"
    # The web dialog closes after each film it adds.
    And I tap on "ADD_FILMS"
    And I send "${profile.filmInterstellar}" to "SEARCH_FIELD"
    And I tap on "RESULT_INTERSTELLAR"
    Then I verify page for following items
      | INCEPTION    |
      | INTERSTELLAR |
    When I tap on "INTERSTELLAR_UP"
    And I tap on "INCEPTION_REMOVE"
    Then I verify page for following items
      | INTERSTELLAR |
    And "INCEPTION" should not be visible
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @web @FR-07.7
  Scenario: The owner renames a list
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "EDIT"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listNewTitle}" to "TITLE"
    And I send "${profile.listDescription}" to "DESCRIPTION"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @web @FR-07.8
  Scenario: A signed-in visitor opens someone else's list from their cinema
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.visitorEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${profile.webOwnerUsername}?tab=lists"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "FIRST_LIST"
    And I use "ListPage" page
    Then I verify page for following items
      | REPORT |
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${profile.webOwnerUsername}?tab=lists"
    Then I should be on "MyCinemaPage" page
    When I tap on "FIRST_LIST"
    Then I should be on "ListPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @android @ios @FR-07.7 @FR-07.9
  Scenario: The owner creates a list in the app and deletes it
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I send "${profile.listDescription}" to "DESCRIPTION"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    And I verify page for following items
      | OWNER     |
      | ADD_FILMS |
      | EDIT      |
      | DELETE    |
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @android @ios @FR-07.7
  Scenario: The owner adds films to a list in the app, reorders them and removes one
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "ADD_FILMS"
    And I send "${profile.filmInception}" to "SEARCH_FIELD"
    And I tap on "SEARCH"
    And I tap on "RESULT_INCEPTION"
    Then I verify page for following items
      | INCEPTION |
    When I tap on "ADD_FILMS"
    And I send "${profile.filmInterstellar}" to "SEARCH_FIELD"
    And I tap on "SEARCH"
    And I tap on "RESULT_INTERSTELLAR"
    Then I verify page for following items
      | INCEPTION    |
      | INTERSTELLAR |
    When I tap on "INTERSTELLAR_UP"
    And I tap on "INCEPTION_REMOVE"
    Then I verify page for following items
      | INTERSTELLAR |
    And "INCEPTION" should not be visible
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page

  @android @ios @FR-07.7
  Scenario: The owner renames a list in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "LISTS_TAB"
    And I tap on "NEW_LIST"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listTitle}" to "TITLE"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "EDIT"
    Then I should be on "ListEditorPage" page
    When I send "${profile.listNewTitle}" to "TITLE"
    And I send "${profile.listDescription}" to "DESCRIPTION"
    And I tap on "SAVE"
    Then I should be on "ListPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "MyCinemaPage" page
