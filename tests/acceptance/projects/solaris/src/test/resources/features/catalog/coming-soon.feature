Feature: Coming Soon
  Anyone can see the films released from today on, nearest first and grouped by month, with the
  Turkish date when there is one and a "Worldwide date" label otherwise, and filter them by one
  genre (FR-06.2–FR-06.4). Needs yarn dev and the seed (yarn db:reset), whose upcoming films are
  dated from the day of the reset: run yarn db:reset again if it was more than a week ago. With a
  TMDB token, the daily sync replaces them with TMDB's list and these scenarios no longer apply.
  Each film's bookmark adds it to the watchlist (FR-06.6): the scenario uses demo06, whose
  watchlist no other scenario checks, and takes the film off again, so it can run again. On a
  desktop wall the bookmark shows only on hover, so the scenarios use the list view.

  @web @smoke @FR-06.2
  Scenario: A guest sees the upcoming films
    Given I open "/coming-soon"
    Then I should be on "ComingSoonPage" page
    And I verify page for following items
      | FILM_LANTERN_KEEPER    |
      | FILM_PAPER_COMETS      |
      | FILM_HARBOUR_OF_ECHOES |
      | ATTRIBUTION            |

  @web @FR-06.3
  Scenario: A film without a Turkish date shows its worldwide date
    Given I open "/coming-soon"
    Then I should be on "ComingSoonPage" page
    And I verify page for following items
      | PAPER_COMETS_WORLDWIDE |

  @web @FR-06.4
  Scenario: Choosing a genre shows its films
    Given I open "/coming-soon"
    Then I should be on "ComingSoonPage" page
    When I tap on "GENRE_HORROR"
    Then I verify page for following items
      | FILM_LANTERN_KEEPER |

  @web @FR-06.4
  Scenario: A genre with no upcoming film is not offered, and its address leads back to all genres
    Given I open "/coming-soon?genre=37"
    Then I should be on "ComingSoonPage" page
    And I verify page for following items
      | SHOW_ALL     |
      | GENRE_HORROR |
    And "GENRE_WESTERN" should not be visible
    When I tap on "SHOW_ALL"
    Then I verify page for following items
      | FILM_PAPER_COMETS |

  @web @FR-06.4
  Scenario: A genre in the address opens the filtered list
    Given I open "/coming-soon?genre=27"
    Then I should be on "ComingSoonPage" page
    And I verify page for following items
      | FILM_LANTERN_KEEPER |

  @web @FR-06.6
  Scenario: A guest's bookmark asks them to log in
    Given I open "/coming-soon"
    Then I should be on "ComingSoonPage" page
    When I tap on "VIEW_LIST"
    And I tap on "HARBOUR_BOOKMARK"
    And I tap on "GUEST_PROMPT_LOG_IN"
    Then I should be on "LogInPage" page

  @web @FR-06.6
  Scenario: A signed-in user adds an upcoming film to the watchlist and takes it off again
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${soon.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/coming-soon"
    Then I should be on "ComingSoonPage" page
    When I tap on "VIEW_LIST"
    And I tap on "HARBOUR_BOOKMARK"
    Then I verify page for following items
      | HARBOUR_ON_WATCHLIST |
    When I tap on "HARBOUR_BOOKMARK"
    Then I verify page for following items
      | HARBOUR_NOT_ON_WATCHLIST |

  @android @ios @FR-06.2
  Scenario: In the app, Coming Soon opens from Search and lists the nearest film
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "CatalogNav.SEARCH_TAB"
    And I tap on "ComingSoonPage.OPEN_FROM_SEARCH"
    Then I should be on "ComingSoonPage" page
    And I verify page for following items
      | FILM_LANTERN_KEEPER |
