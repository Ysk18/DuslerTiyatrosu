Feature: Favorite films
  The owner chooses at most four favorite films from the film database, changes their order and
  removes them; the lobby shows them in the chosen order (FR-07.2, FR-07.1). Uses the seeded films
  Inception and Interstellar (db/seed) and seeded demo users (yarn db:reset). Each scenario removes
  the favorites it added. In the app each scenario needs a fresh app (logged out).

  @web @FR-07.2
  Scenario: The owner picks two favorites, puts the second first, and removes them again
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_FAVORITES"
    Then I should be on "FavoritesPage" page
    When I send "${profile.filmInception}" to "SEARCH_FIELD"
    And I tap on "RESULT_INCEPTION"
    And I send "${profile.filmInterstellar}" to "SEARCH_FIELD"
    And I tap on "RESULT_INTERSTELLAR"
    Then I verify page for following items
      | INCEPTION    |
      | INTERSTELLAR |
    When I tap on "INTERSTELLAR_UP"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | FAVORITE_INCEPTION |
    When I tap on "EDIT_FAVORITES"
    Then I should be on "FavoritesPage" page
    When I tap on "INCEPTION_REMOVE"
    And I tap on "INTERSTELLAR_REMOVE"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    And "FAVORITE_INCEPTION" should not be visible

  @android @ios @FR-07.2
  Scenario: The owner picks two favorites in the app, puts the second first, and removes them again
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_FAVORITES"
    Then I should be on "FavoritesPage" page
    When I tap on "ADD"
    And I send "${profile.filmInception}" to "SEARCH_FIELD"
    And I tap on "SEARCH"
    And I tap on "RESULT_INCEPTION"
    Then I verify page for following items
      | INCEPTION |
    When I tap on "ADD"
    And I send "${profile.filmInterstellar}" to "SEARCH_FIELD"
    And I tap on "SEARCH"
    And I tap on "RESULT_INTERSTELLAR"
    Then I verify page for following items
      | INCEPTION    |
      | INTERSTELLAR |
    When I tap on "INTERSTELLAR_MORE"
    And I tap on "INTERSTELLAR_UP"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | FAVORITE_1 |
      | FAVORITE_2 |
    When I tap on "EDIT_FAVORITES"
    Then I should be on "FavoritesPage" page
    When I tap on "INCEPTION_MORE"
    And I tap on "INCEPTION_REMOVE"
    And I tap on "INTERSTELLAR_MORE"
    And I tap on "INTERSTELLAR_REMOVE"
    Then "INCEPTION" should not be visible
    And "INTERSTELLAR" should not be visible
    When I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
