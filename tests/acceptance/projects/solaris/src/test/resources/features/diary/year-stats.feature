@web
Feature: Yearly statistics
  A user sees their statistics for a chosen year: films and hours watched, films per month, the
  rating distribution and the top genres and directors (FR-08.8). The statistics screen is web
  only (W-STATS-01, the Stats tab of a cinema; FR-08.9). Uses the seeded demo user baran and the
  seeded film Arrival (yarn db:reset); the scenario deletes the entry it logged.

  @FR-08.8 @FR-08.9
  Scenario: A film logged today counts in this year's statistics, and another year can be chosen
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
    # The diary has no statistics link (W-DIARY-03): open the statistics by their address.
    When I open "/u/${diary.username}?tab=stats"
    Then I should be on "YearStatsPage" page
    And I verify page for following items
      | YEAR          |
      | FIGURES       |
      | PER_MONTH     |
      | RATINGS       |
      | TOP_GENRES    |
      | TOP_DIRECTORS |
    When I tap on "PREVIOUS_YEAR"
    Then I verify page for following items
      | YEAR      |
      | NEXT_YEAR |
    # The statistics page has no diary link (W-STATS-01): open the diary by its address.
    When I open "/u/${diary.username}?tab=diary"
    Then I should be on "DiaryPage" page
    When I tap on "DELETE_ENTRY"
    And I tap on "CONFIRM_DELETE"
    Then I should be on "DiaryPage" page
