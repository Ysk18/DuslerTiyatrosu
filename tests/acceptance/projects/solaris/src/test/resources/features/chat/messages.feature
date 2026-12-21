Feature: Chat messages
  A spoiler stays veiled until the reader shows it (FR-11.11), a room moderator marks someone else's
  message as a spoiler (FR-11.17), and two matches start a private conversation with "Message" and
  write in it (FR-11.12, FR-11.16). The room and the matches come
  from db/seed/092_chat_demo_acceptance_messages.sql: run `yarn db:reset` before a run, because
  sending messages and opening conversations change them. In the app each scenario needs a fresh
  app (logged out).

  @web @FR-11.11
  Scenario: A spoiler stays hidden until it is shown, and a user tags their own
    Given I open "/login?next=/rooms/01900000-0000-7000-8000-00000000d003"
    Then I should be on "LogInPage" page
    When I send "${chat.spoilerWebEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomPage" page
    And I verify page for following items
      | SHOW_SPOILER |
    And "SPOILER_TEXT" should not be visible
    When I tap on "SHOW_SPOILER"
    Then I verify page for following items
      | SPOILER_TEXT |
    When I tap on "SPOILER"
    And I send "${chat.spoilerMessage}" to "COMPOSER"
    And I tap on "SEND"
    Then I verify page for following items
      | SECOND_MESSAGE_VEILED |

  @android @ios @FR-11.11
  Scenario: A spoiler stays hidden until it is shown in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.spoilerAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "ROOMS_TAB"
    Then I should be on "RoomListPage" page
    When I tap on "SCREENING_ROOM"
    Then I should be on "RoomPage" page
    And I verify page for following items
      | SHOW_SPOILER |
    And "SPOILER_TEXT" should not be visible
    When I tap on "SHOW_SPOILER"
    Then I verify page for following items
      | SPOILER_TEXT |

  @web @FR-11.17
  Scenario: A room moderator marks a message as a spoiler
    Given I open "/login?next=/rooms/01900000-0000-7000-8000-00000000d004"
    Then I should be on "LogInPage" page
    When I send "${chat.markWebEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomPage" page
    When I tap on "MESSAGE_MORE"
    And I tap on "MARK_SPOILER"
    Then I verify page for following items
      | MARKED_SPOILER |
    And "MARKED_TEXT" should not be visible
    When I tap on "MARKED_SPOILER"
    Then I verify page for following items
      | MARKED_TEXT |

  @android @ios @FR-11.17
  Scenario: A message a room moderator marked stays hidden in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.markAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "ROOMS_TAB"
    Then I should be on "RoomListPage" page
    When I tap on "SPOILER_ROOM"
    Then I should be on "RoomPage" page
    And I verify page for following items
      | MARKED_SPOILER |
    And "MARKED_TEXT" should not be visible
    When I tap on "MARKED_SPOILER"
    Then I verify page for following items
      | MARKED_TEXT |

  @web @FR-11.12 @FR-11.16
  Scenario: A user messages their match
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${chat.matchWebEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    When I tap on "MATCHES_TAB"
    And I tap on "MESSAGE"
    Then I should be on "ConversationPage" page
    And I verify page for following items
      | NAME     |
      | COMPOSER |
    When I send "${chat.privateMessage}" to "COMPOSER"
    And I tap on "SEND"
    Then I verify page for following items
      | FIRST_MESSAGE |

  @android @ios @FR-11.12 @FR-11.16
  Scenario: A user messages their match in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.matchAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "FILM_TWINS"
    Then I should be on "FilmTwinsPage" page
    When I tap on "MATCHES_TAB"
    And I tap on "MESSAGE"
    Then I should be on "ConversationPage" page
    When I send "${chat.privateMessage}" to "COMPOSER"
    And I tap on "SEND"
    Then I verify page for following items
      | FIRST_MESSAGE |
