Feature: The person page
  A director's or actor's page lists their films by role, and each film leads to its page
  (FR-05.4). Needs yarn dev and the seeded catalogue (yarn db:reset): Christopher Nolan (525)
  directed Inception and Interstellar; Leonardo DiCaprio (6193) acted in Inception. Without a TMDB
  token the biography and dates stay empty, so they are not checked.

  @web @FR-05.4
  Scenario: A director's page lists the films they directed
    Given I open "/person/525"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | NAME                  |
      | DIRECTED_INCEPTION    |
      | DIRECTED_INTERSTELLAR |
      | ATTRIBUTION           |

  @web @FR-05.4 @FR-05.3
  Scenario: A film in the filmography opens its film page
    Given I open "/person/525"
    Then I should be on "PersonPage" page
    When I tap on "DIRECTED_INTERSTELLAR"
    Then I should be on "FilmPage" page
    And I verify page for following items
      | TITLE |

  @web @FR-05.4
  Scenario: An actor's page lists the films they acted in
    Given I open "/person/6193"
    Then I should be on "PersonPage" page
    And I verify page for following items
      | NAME            |
      | ACTED_INCEPTION |

  @web @FR-05.4
  Scenario: A person who is not in the catalogue shows Nothing here
    Given I open "/person/999999999"
    Then I should be on "NotFoundPage" page
