Feature: Reviews
  A user writes a review of a diary entry and may mark it as a spoiler; a spoiler review stays
  hidden from other readers until they choose "Show spoiler" (FR-08.3), while its author reads it
  open in their own diary with a Spoiler label. Each film's page shows the Solaris
  average and the reviews the viewer may see, newest first, to guests too (FR-08.7): on the web
  with #161, in the app with #163. Uses the seeded demo users baran and firat and the seeded film
  Arrival (yarn db:reset); each scenario deletes the entries it logged. In the app each scenario
  needs a fresh app (logged out).

  @web @FR-08.3
  Scenario: The author reads their own spoiler review open in the diary, with a Spoiler label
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
    And I verify page for following items
      | TEXT    |
      | SPOILER |
      | SAVE    |
    When I send "${diary.review}" to "TEXT"
    And I tap on "SPOILER"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | REVIEW_TEXT   |
      | SPOILER_LABEL |
      | EDIT_REVIEW   |
    And "SHOW_SPOILER" should not be visible
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  @web @FR-08.3
  Scenario: Another reader sees a spoiler review only after "Show spoiler"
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
    And I tap on "SPOILER"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | SPOILER_LABEL |
    When I tap on "AppShell.USER_MENU"
    And I tap on "AppShell.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.visitorEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | SHOW_SPOILER |
    And "REVIEW_TEXT" should not be visible
    When I tap on "SHOW_SPOILER"
    Then I verify page for following items
      | REVIEW_TEXT |
    When I tap on "AppShell.USER_MENU"
    And I tap on "AppShell.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${diary.email}" to "EMAIL"
    And I send "${diary.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  # Needs #161 (web: the reviews on the film page).
  @web @pending @FR-08.3 @FR-08.7
  Scenario: The film page shows the average and the viewer's spoiler review behind "Show spoiler"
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
    When I tap on "WRITE_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SPOILER"
    And I tap on "SAVE"
    Then I should be on "DiaryPage" page
    When I open "/film/${diary.film.id}"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | AVERAGE       |
      | SHOW_SPOILER  |
      | EDIT_IN_DIARY |
    And "REVIEW_TEXT" should not be visible
    When I tap on "SHOW_SPOILER"
    Then I verify page for following items
      | REVIEW_TEXT |
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page

  # Needs #161 (web: the reviews on the film page).
  @web @pending @FR-08.7
  Scenario: A guest sees the film's Solaris rating and reviews
    Given I open "/film/${diary.film.id}"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | REVIEWS |

  # Needs #163 (app: the reviews on the film page).
  @android @ios @pending @FR-08.3 @FR-08.7
  Scenario: A spoiler review on the film page stays hidden until it is shown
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
      | REVIEWS |
    When I tap on "LOG_FILM"
    Then I should be on "LogFilmPage" page
    When I tap on "RATING_4"
    And I tap on "ADD_REVIEW"
    Then I should be on "ReviewEditorPage" page
    When I send "${diary.review}" to "TEXT"
    And I tap on "SPOILER"
    And I tap on "SAVE"
    Then I should be on "LogFilmPage" page
    When I tap on "SAVE"
    Then I should be on "FilmDiaryPage" page
    And I verify page for following items
      | AVERAGE       |
      | SHOW_SPOILER  |
      | EDIT_IN_DIARY |
    And "REVIEW_TEXT" should not be visible
    When I tap on "SHOW_SPOILER"
    Then I verify page for following items
      | REVIEW_TEXT |
    When I tap on "EDIT_IN_DIARY"
    Then I should be on "DiaryPage" page
    And I verify page for following items
      | SPOILER_LABEL |
      | REVIEW_TEXT   |
    When I tap on "ENTRY_MORE"
    And I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
