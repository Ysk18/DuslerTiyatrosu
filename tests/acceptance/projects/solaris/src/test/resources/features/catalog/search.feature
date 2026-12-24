Feature: Search
  Films are found by title, also with a typo or part of it, and people by name (FR-05.5); the
  results can be filtered (FR-05.6). On the web the top bar suggests while typing (W-SEARCH-01) and
  "See all results" opens the results page (W-SEARCH-02); the app searches on its Search tab
  (M-SEARCH-02). The landing page (W-AUTH-01) has no search field, so a guest starts from Coming
  soon. Needs yarn dev and the seeded catalogue (yarn db:reset).

  @web @smoke @FR-05.5
  Scenario: Typing part of a title suggests the film, and choosing it opens its page
    Given I open "/coming-soon"
    When I send "${catalog.partialTitle}" to "SearchBox.FIELD"
    And I tap on "SearchBox.FILM_INCEPTION"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | TITLE |

  @web @FR-05.5
  Scenario: Typing a person's name suggests them, and choosing them opens their page
    Given I open "/coming-soon"
    When I send "${catalog.personName}" to "SearchBox.FIELD"
    And I tap on "SearchBox.PERSON_NOLAN"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | DIRECTED_INCEPTION |

  @web @FR-05.5
  Scenario: A title with a typo still finds the film
    Given I open "/search?q=${catalog.typoTitle}"
    Then I should be on "SearchPage" page
    And I verify page for following items
      | FILM_INCEPTION |

  @web @FR-05.5
  Scenario: "See all results" opens the results page with films and people
    Given I open "/coming-soon"
    When I send "${catalog.personName}" to "SearchBox.FIELD"
    And I tap on "SearchBox.SEE_ALL"
    Then I should be on "SearchPage" page
    And I verify page for following items
      | PERSON_NOLAN |

  @web @FR-05.5
  Scenario: A search with no match says so
    Given I open "/search?q=${catalog.noMatch}"
    Then I should be on "SearchPage" page
    And I verify page for following items
      | NO_RESULTS |

  @web @FR-05.6
  Scenario: A genre the film does not have filters it out
    Given I open "/search?q=${catalog.partialTitle}"
    Then I should be on "SearchPage" page
    And I verify page for following items
      | FILM_INCEPTION |
    When I tap on "FILTERS"
    And I tap on "GENRE_DRAMA"
    And I tap on "FILTERS_CLOSE"
    Then I verify page for following items
      | NO_FILM_MATCHES |

  @web @FR-05.6
  Scenario: A genre the film has keeps it in the results
    Given I open "/search?q=${catalog.partialTitle}"
    Then I should be on "SearchPage" page
    When I tap on "FILTERS"
    And I tap on "GENRE_SCIENCE_FICTION"
    And I tap on "FILTERS_CLOSE"
    Then I verify page for following items
      | FILM_INCEPTION |

  @android @ios @FR-05.5
  Scenario: In the app, a search with no match says so
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "CatalogNav.SEARCH_TAB"
    Then I should be on "SearchPage" page
    When I send "${catalog.noMatch}" to "FIELD"
    Then I verify page for following items
      | NO_RESULTS |
