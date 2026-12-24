Feature: Watchlist and rating on the film page
  In the app a logged-in user rates a film from its page in half stars and removes the rating
  (FR-08.2), and adds a film to their watchlist and removes it; logging the film takes it off the
  watchlist by itself (FR-08.6, FR-08.9). These controls come to the film page with #163, so every
  scenario here is pending until it is merged. The web has no "Add to watchlist" and no rating on
  the film page yet. Uses the seeded demo user baran and the seeded film Arrival (yarn db:reset);
  each scenario leaves the film unrated and off the watchlist. Each scenario needs a fresh app
  (logged out).

  # Needs #163.
  @android @ios @pending @FR-08.2
  Scenario: A film is rated from its page and the rating is removed
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "DiaryNav.SEARCH_TAB"
    Then I should be on "DiarySearchPage" page
    When I send "${diary.film.title}" to "FIELD"
    And I tap on "DIARY_FILM"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | RATING    |
      | NOT_RATED |
    When I tap on "RATING_4"
    And I tap on "RATING_3_5"
    Then I verify page for following items
      | YOUR_RATING_3_5 |
      | CLEAR_RATING    |
    When I tap on "CLEAR_RATING"
    Then I verify page for following items
      | NOT_RATED |

  # Needs #163.
  @android @ios @pending @FR-08.6
  Scenario: A film added to the watchlist shows in the cinema and can be taken off again
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "DiaryNav.SEARCH_TAB"
    Then I should be on "DiarySearchPage" page
    When I send "${diary.film.title}" to "FIELD"
    And I tap on "DIARY_FILM"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | ADD_TO_WATCHLIST |
    When I tap on "WATCHLIST"
    Then I verify page for following items
      | ON_WATCHLIST |
    When I tap on "DiaryNav.PROFILE_TAB"
    Then I should be on "DiaryWatchlistPage" page
    When I tap on "WATCHLIST_TAB"
    Then I verify page for following items
      | DIARY_FILM |
    When I tap on "DiaryNav.SEARCH_TAB"
    Then I should be on "FilmDiaryPage" page
    When I tap on "WATCHLIST"
    Then I verify page for following items
      | ADD_TO_WATCHLIST |

  # Needs #163. The review makes "Edit in your diary" appear, the way to delete the entry again.
  @android @ios @pending @FR-08.6 @FR-08.1
  Scenario: Logging a film takes it off the watchlist
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "DiaryNav.SEARCH_TAB"
    Then I should be on "DiarySearchPage" page
    When I send "${diary.film.title}" to "FIELD"
    And I tap on "DIARY_FILM"
    Then I should be on "FilmDiaryPage" page
    When I tap on "WATCHLIST"
    Then I verify page for following items
      | ON_WATCHLIST |
    When I tap on "LOG_FILM"
    Then I should be on "LogFilmPage" page
    When I tap on "ADD_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "LogFilmPage" page
    When I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | ADD_TO_WATCHLIST |
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    When I tap on "ENTRY_MORE"
    And I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
