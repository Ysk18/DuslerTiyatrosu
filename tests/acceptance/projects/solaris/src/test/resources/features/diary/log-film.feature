Feature: Log a film
  A logged-in user logs a film as watched: today's date by default, an optional half-star rating,
  an optional review and a rewatch mark; the same film can be logged again (FR-08.1, FR-08.2,
  FR-08.9; UC-08.1). Log a film is M-DIARY-01 in the app and the W-DIARY-01 dialog on the web,
  opened from the diary or, once #161 (web) and #163 (app) are merged, from the film's page.
  Uses the seeded demo user baran and the seeded film Arrival (yarn db:reset). Each scenario
  deletes the entries it logged, so it can run again. In the app each scenario needs a fresh app
  (logged out).

  @web @smoke @FR-08.1 @FR-08.2 @FR-08.9
  Scenario: A film logged with today's date and a rating appears in the diary
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    When I tap on "LOG"
    Then I should be on "LogFilmPage" page
    And I verify page for following items
      | FILM_SEARCH |
      | DATE        |
      | RATING      |
      | REWATCH     |
    When I send "${diary.film.title}" to "FILM_SEARCH"
    And I tap on "FIRST_RESULT"
    And I tap on "RATING_4"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | EDIT_ENTRY   |
      | FOUR_STARS   |
      | WRITE_REVIEW |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  @web @FR-08.1
  Scenario: The same film logged again is a separate rewatch entry
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    When I tap on "LOG"
    Then I should be on "LogFilmPage" page
    When I send "${diary.film.title}" to "FILM_SEARCH"
    And I tap on "FIRST_RESULT"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | EDIT_ENTRY |
    When I tap on "LOG"
    Then I should be on "LogFilmPage" page
    When I send "${diary.film.title}" to "FILM_SEARCH"
    And I tap on "FIRST_RESULT"
    And I tap on "REWATCH"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | EDIT_ENTRY   |
      | REWATCH_MARK |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  @web @FR-08.1
  Scenario: Saving without a film asks for the film and keeps the form
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    When I tap on "LOG"
    Then I should be on "LogFilmPage" page
    When I tap on "RATING_4"
    And I tap on "SAVE"
    Then I verify page for following items
      | ERROR       |
      | FILM_SEARCH |
      | RATING      |
    When I tap on "CLOSE"
    Then I should be on "DiaryPage" page

  @web @FR-08.1 @FR-08.2
  Scenario: A film logged from its page has the film already chosen
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/film/${diary.film.id}"
    Then I should be on "FilmDiaryPage" page
    When I tap on "LOG_FILM"
    Then I should be on "LogFilmPage" page
    And I verify page for following items
      | DIARY_FILM |
      | DATE       |
    And "FILM_SEARCH" should not be visible
    And "CHANGE_FILM" should not be visible
    When I tap on "RATING_4"
    And I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | AVERAGE |
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | FOUR_STARS |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  # Needs #163 (app: the diary actions and reviews on the film page, the only way into the diary).
  # The review is what makes "Edit in your diary" appear, which leads to the diary to delete the entry.
  @android @ios @pending @FR-08.1 @FR-08.2 @FR-08.3 @FR-08.9
  Scenario: A film logged from its page with a rating and a review shows on the film page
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
    When I tap on "LOG_FILM"
    Then I should be on "LogFilmPage" page
    And I verify page for following items
      | DATE       |
      | RATING     |
      | REWATCH    |
      | ADD_REVIEW |
    When I tap on "RATING_4"
    And I tap on "ADD_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "LogFilmPage" page
    When I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | AVERAGE       |
      | REVIEW_TEXT   |
      | EDIT_IN_DIARY |
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | FOUR_STARS  |
      | REVIEW_TEXT |
    When I tap on "ENTRY_MORE"
    Then I verify page for following items
      | EDIT_REVIEW |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  # Needs #163 (the way into the diary). Logs from the diary's own button, with the film search.
  @android @ios @pending @FR-08.1
  Scenario: A film found by search in the diary is logged as a rewatch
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
    When I tap on "LOG_FILM"
    Then I should be on "LogFilmPage" page
    When I tap on "ADD_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "LogFilmPage" page
    When I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    When I tap on "LOG"
    Then I should be on "LogFilmPage" page
    When I send "${diary.film.title}" to "FILM_SEARCH"
    And I tap on "FIRST_RESULT"
    And I tap on "REWATCH"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | ENTRY_MORE   |
      | REWATCH_MARK |
    When I tap on "ENTRY_MORE"
    And I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
    When I tap on "ENTRY_MORE"
    And I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
