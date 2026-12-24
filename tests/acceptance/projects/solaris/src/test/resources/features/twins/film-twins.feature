Feature: Film twins
  A user finds the people whose film taste is closest to theirs, opens a twin's detail, and sends or
  withdraws a match request (FR-09.2–FR-09.4; M-TWINS-02 and M-TWINS-01 in the app, W-TWINS-02 and
  W-TWINS-01 on the web). Twins need enough ratings: the seeded Admin has none. Uses seeded demo
  accounts (yarn db:reset; the recommender works the twins out when the API starts): ada to look,
  demo01 on the web and demo02 in the app to send a request, which every scenario withdraws again.
  ada's first twin is deniz, the seeded verified critic: run these before verified/revoke.feature,
  which removes deniz's blue tick, or after yarn db:reset. The accept, decline and block scenarios
  use demo19 to demo24 (one taste group, so each is on the others' lists); an accepted match and a
  declined request stay, so run yarn db:reset before running them again. In the app each scenario
  needs a fresh app (logged out).

  @web @FR-09.2 @FR-09.3 @FR-03.4
  Scenario: A user sees their film twins and opens one
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN          |
      | SEND_REQUEST  |
      | TWIN_VERIFIED |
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

  @web @FR-09.4 @FR-09.5
  Scenario: An accepted request makes a match, and the match can message at once
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${twins.acceptRequesterEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${twins.acceptTargetUsername}"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "SEND_REQUEST"
    Then I verify page for following items
      | WITHDRAW |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.acceptTargetEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    When I tap on "REQUESTS_TAB"
    And I tap on "ACCEPT"
    Then I verify page for following items
      | MATCHED |
    When I tap on "MATCHED_MESSAGE"
    Then I should be on "ConversationPage" page

  @web @FR-09.4
  Scenario: A declined request is never announced: the sender still sees "Request sent"
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${twins.declineRequesterEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${twins.declineTargetUsername}"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "SEND_REQUEST"
    Then I verify page for following items
      | WITHDRAW |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.declineTargetEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    When I tap on "REQUESTS_TAB"
    And I tap on "DECLINE"
    Then I verify page for following items
      | DECLINE_CONFIRMATION |
    When I tap on "DECLINE_CONFIRM"
    Then I verify page for following items
      | NO_REQUESTS |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${twins.declineRequesterEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${twins.declineTargetUsername}"
    Then I should be on "VisitedCinemaPage" page
    And I verify page for following items
      | WITHDRAW |

  @web @FR-09.6 @FR-02.6
  Scenario: A blocked twin leaves the list, and comes back after an unblock
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.blockerEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN_DEMO19 |
    When I open "/u/${twins.blockedUsername}"
    Then I should be on "VisitedCinemaPage" page
    When I tap on "MORE"
    And I tap on "BLOCK"
    Then I should be on "BlockSheet" page
    When I tap on "BLOCK"
    # Their cinema is "not found" once the block is saved; only then is the list read.
    And I open "/u/${twins.blockedUsername}"
    Then I should be on "CinemaNotFoundPage" page
    When I open "/twins"
    Then I should be on "FilmTwinsPage" page
    # The list is loaded before the absence is checked, which would pass at once on an empty page.
    And I verify page for following items
      | TWIN |
    And "TWIN_DEMO19" should not be visible
    When I open "/settings/blocked"
    Then I should be on "BlockedUsersPage" page
    When I tap on "UNBLOCK"
    And I tap on "CONFIRM_UNBLOCK"
    Then I verify page for following items
      | EMPTY |
    When I open "/twins"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN_DEMO19 |
