Feature: The film page
  Anyone can open a film's page: the film, its facts, overview, director and cast, and the TMDB
  attribution (FR-05.3). Names lead to person pages (FR-05.4). Needs the app running (yarn dev in
  the dev container, http://localhost:8080) and the seeded catalogue (yarn db:reset): Inception
  (27205), directed by Christopher Nolan, with Leonardo DiCaprio. The seed's ratings put Interstellar
  on Inception's "also liked" and Inception on Interstellar's (FR-10.2). The seed's one platform
  (Netflix in Turkey, for the Movie Night result) is not checked here. The app has no guest
  browsing, so its scenarios log in.

  @web @smoke @FR-05.3
  Scenario: A guest sees a film with its facts, people and the TMDB attribution
    Given I open "/film/27205"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | TITLE          |
      | FACTS          |
      | OVERVIEW       |
      | DIRECTOR_NOLAN |
      | CAST_DICAPRIO  |
      | ATTRIBUTION    |

  @web @FR-05.3 @FR-05.4
  Scenario: The director's name opens their person page
    Given I open "/film/27205"
    Then I should be on "FilmPage" page
    When I tap on "DIRECTOR_NOLAN"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | NAME                  |
      | DIRECTED_INCEPTION    |
      | DIRECTED_INTERSTELLAR |

  @web @FR-05.3 @FR-05.4
  Scenario: An actor in the cast opens their person page
    Given I open "/film/27205"
    Then I should be on "FilmPage" page
    When I tap on "CAST_DICAPRIO"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | NAME            |
      | ACTED_INCEPTION |

  @web @FR-10.2
  Scenario: "People who liked this also liked" opens another film with its own list
    Given I open "/film/27205"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | ALSO_LIKED              |
      | ALSO_LIKED_INTERSTELLAR |
      | ATTRIBUTION             |
    When I tap on "ALSO_LIKED_INTERSTELLAR"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | TITLE                |
      | ALSO_LIKED_INCEPTION |

  @web @FR-05.3
  Scenario: A film that is not in the catalogue shows Nothing here
    Given I open "/film/999999999"
    Then I should be on "NotFoundPage" page

  @android @ios @FR-05.3 @FR-05.4
  Scenario: In the app, a film found in Search shows the film and leads to its director
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "CatalogNav.SEARCH_TAB"
    Then I should be on "SearchPage" page
    When I send "${catalog.filmTitle}" to "FIELD"
    And I tap on "FILM_INCEPTION"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | TITLE          |
      | FACTS          |
      | DIRECTOR_NOLAN |
    When I tap on "DIRECTOR_NOLAN"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | NAME |
