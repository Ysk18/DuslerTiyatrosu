Feature: Edit the diary
  A user changes and deletes their own diary entries, ratings and reviews (FR-08.4), and browses
  their diary newest first, filtered by month in the app (FR-08.5). The diary is M-DIARY-04 in the
  app and the Diary tab of the web cinema (W-DIARY-03); the app reaches it from the film page's
  "Edit in your diary" (#163). Uses the seeded demo user baran and the seeded film Arrival
  (yarn db:reset); each scenario deletes the entries it logged. In the app each scenario needs a
  fresh app (logged out).

  @web @FR-08.4 @FR-08.2
  Scenario: The rating of a diary entry is changed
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
    And I tap on "RATING_4"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | FOUR_STARS |
    When I tap on "EDIT_ENTRY"
    Then I should be on "EditEntryPage" page
    And I verify page for following items
      | DATE    |
      | REWATCH |
    When I tap on "RATING_3_5"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | THREE_AND_A_HALF_STARS |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  @web @FR-08.4 @FR-08.3
  Scenario: A review is changed, then deleted, and the entry can have a new one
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
    When I tap on "WRITE_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | REVIEW_TEXT |
      | EDIT_REVIEW |
    When I tap on "EDIT_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.reviewEdited}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | REVIEW_TEXT |
    When I tap on "EDIT_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I tap on "DELETE"
    # Deleting a review asks first (W-DIARY-02).
    And I tap on "DELETE_CONFIRM"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | WRITE_REVIEW |
    And "REVIEW_TEXT" should not be visible
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  @web @FR-08.4
  Scenario: Deleting an entry asks first, and Cancel keeps it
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
    When I tap on "DELETE_ENTRY"
    Then I verify page for following items
      | CONFIRM_DELETE |
      | CANCEL_DELETE  |
    When I tap on "CANCEL_DELETE"
    Then I verify page for following items
      | EDIT_ENTRY |
    And "CONFIRM_DELETE" should not be visible
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
    And "EDIT_ENTRY" should not be visible

  # Needs #163 (app: "Edit in your diary" on the film page is the way into the diary).
  @android @ios @pending @FR-08.4 @FR-08.2 @FR-08.3
  Scenario: In the app an entry's rating is changed and its review deleted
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
    When I tap on "RATING_4"
    And I tap on "ADD_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "LogFilmPage" page
    When I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    When I tap on "ENTRY_MORE"
    And I tap on "EDIT_ENTRY"
    Then I should be on "EditEntryPage" page
    And I verify page for following items
      | DATE    |
      | REWATCH |
    When I tap on "RATING_3_5"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | THREE_AND_A_HALF_STARS |
      | REVIEW_TEXT            |
    # The entry's actions are in its ⋮ menu (M-DIARY-04, UI-071).
    When I tap on "ENTRY_MORE"
    Then I verify page for following items
      | EDIT_REVIEW |
    When I tap on "EDIT_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.reviewEdited}" to "TEXT"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | REVIEW_TEXT |
    When I tap on "ENTRY_MORE"
    And I tap on "EDIT_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I tap on "DELETE"
    And I tap on "DELETE_CONFIRM"
    Then I should be on "DiaryPage" page
    And "REVIEW_TEXT" should not be visible
    When I tap on "ENTRY_MORE"
    Then I verify page for following items
      | WRITE_REVIEW |
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  # Needs #163 (the way into the diary). The web diary has no year or month filter yet.
  @android @ios @pending @FR-08.5
  Scenario: The diary filtered to this month shows the film logged today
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
    When I tap on "MONTH"
    Then I verify page for following items
      | ALL_MONTHS |
      | THIS_MONTH |
    When I tap on "THIS_MONTH"
    Then I verify page for following items
      | ENTRY_MORE |
    When I tap on "MONTH"
    And I tap on "ALL_MONTHS"
    Then I verify page for following items
      | ENTRY_MORE |
    When I tap on "ENTRY_MORE"
    And I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
