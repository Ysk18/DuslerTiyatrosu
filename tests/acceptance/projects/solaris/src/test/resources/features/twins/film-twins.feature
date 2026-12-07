Feature: Film twins
  A user finds the people whose film taste is closest to theirs, opens a twin's detail, and sends or
  withdraws a match request (FR-09.2–FR-09.4; M-TWINS-02 and M-TWINS-01 in the app, W-TWINS-02 and
  W-TWINS-01 on the web). Twins need enough ratings: the seeded Admin has none. Uses seeded demo
  accounts (yarn db:reset; the recommender works the twins out when the API starts): ada to look,
  demo01 on the web and demo02 in the app to send a request, which every scenario withdraws again.
  In the app each scenario needs a fresh app (logged out).

  @web @FR-09.2 @FR-09.3
  Scenario: A user sees their film twins and opens one
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN         |
      | SEND_REQUEST |
    When I tap on "TWIN"
    Then I should be on "TwinDetailPage" page

  @android @ios @FR-09.2 @FR-09.3
  Scenario: A user sees their film twins and opens one in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${twins.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "FILM_TWINS"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN |
    When I tap on "TWIN"
    Then I should be on "TwinDetailPage" page

  @web @FR-09.4
  Scenario: Sending a match request and withdrawing it
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.webRequesterEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    When I tap on "SEND_REQUEST"
    Then I verify page for following items
      | WITHDRAW |
    When I tap on "WITHDRAW"
    Then I verify page for following items
      | WITHDRAW_CONFIRMATION |
    When I tap on "WITHDRAW_CONFIRM"
    Then "WITHDRAW" should not be visible
    When I tap on "REQUESTS_TAB"
    Then I verify page for following items
      | NO_REQUESTS |

  @android @ios @FR-09.4
  Scenario: Sending a match request and withdrawing it in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${twins.appRequesterEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "FILM_TWINS"
    Then I should be on "FilmTwinsPage" page
    When I tap on "SEND_REQUEST"
    Then I verify page for following items
      | WITHDRAW |
    When I tap on "WITHDRAW"
    Then I verify page for following items
      | WITHDRAW_CONFIRMATION |
    When I tap on "WITHDRAW_CONFIRM"
    Then "WITHDRAW" should not be visible
    When I tap on "REQUESTS_TAB"
    Then I verify page for following items
      | NO_REQUESTS |

  @web @FR-09.2
  Scenario: Without enough ratings there are no twins yet
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.noRatingsEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | NOT_ENOUGH_RATINGS |

  @android @ios @FR-09.2
  Scenario: Without enough ratings there are no twins yet in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${twins.noRatingsEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "FILM_TWINS"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | NOT_ENOUGH_RATINGS |
