Feature: Chat rooms
  Users find public rooms and join them, join private rooms with an invite code, create rooms and
  write in them (FR-11.1 to FR-11.4, FR-11.9, FR-11.16; W-CHAT-01 to W-CHAT-08 on the web, M-CHAT-01,
  M-CHAT-04, M-CHAT-06 and M-CHAT-10 in the app), and opening a room clears its unread counter
  (FR-11.14). The rooms come from db/seed/091_chat_demo_acceptance.sql and
  db/seed/093_chat_demo_acceptance_rooms.sql: run `yarn db:reset` before a run, because joining,
  writing and reading change them. In the app each scenario needs a fresh app (logged out).

  @web @FR-11.2 @FR-11.4 @FR-11.9
  Scenario: A user finds a public room, joins it and writes in it
    Given I open "/login?next=/rooms/discover"
    Then I should be on "LogInPage" page
    When I send "${chat.memberEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "DiscoverRoomsPage" page
    When I send "${chat.publicRoomName}" to "SEARCH"
    And I tap on "SEARCH_SUBMIT"
    And I tap on "VIEW_LOUNGE"
    Then I should be on "RoomPreviewDialog" page
    When I tap on "JOIN"
    Then I should be on "ChatRoomsPage" page
    And I verify page for following items
      | ROOM_NAME       |
      | LOUNGE          |
      | WELCOME_MESSAGE |
    When I send "${chat.message}" to "COMPOSER"
    And I tap on "SEND"
    Then I verify page for following items
      | SECOND_MESSAGE |

  @web @FR-11.3
  Scenario: A user joins a private room with its invite code
    Given I open "/login?next=/rooms/join"
    Then I should be on "LogInPage" page
    When I send "${chat.codeEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "JoinWithCodePage" page
    When I send "${chat.inviteCode}" to "CODE"
    And I tap on "JOIN"
    Then I should be on "ChatRoomsPage" page
    And I verify page for following items
      | ROOM_NAME |
      | CLUB      |

  @web @FR-11.1
  Scenario: A user creates a private room
    Given I open "/login?next=/rooms/new"
    Then I should be on "LogInPage" page
    When I send "${chat.creatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "CreateRoomPage" page
    When I send "${chat.newRoomName}" to "NAME"
    And I send "${chat.newRoomDescription}" to "DESCRIPTION"
    And I tap on "PRIVATE"
    And I tap on "CREATE"
    Then I should be on "ChatRoomsPage" page
    And I verify page for following items
      | ROOM_NAME |
      | COMPOSER  |

  @web @FR-11.1 @FR-03.6
  Scenario: Only a verified account can create a public room
    Given I open "/login?next=/rooms/new"
    Then I should be on "LogInPage" page
    When I send "${chat.creatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "CreateRoomPage" page
    When I send "${chat.publicNewRoomName}" to "NAME"
    And I tap on "PUBLIC"
    Then I verify page for following items
      | PUBLIC_NOT_ALLOWED |
      | PRIVATE_CHOSEN     |
      | GET_VERIFIED       |

  @android @ios @FR-11.1 @FR-11.16
  Scenario: A user creates a private room in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.creatorAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "ROOMS_TAB"
    Then I should be on "RoomListPage" page
    When I tap on "NEW_ROOM"
    Then I should be on "CreateRoomPage" page
    When I send "${chat.appNewRoomName}" to "NAME"
    And I send "${chat.newRoomDescription}" to "DESCRIPTION"
    And I tap on "PRIVATE"
    And I tap on "CREATE"
    Then I should be on "RoomPage" page
    And I verify page for following items
      | COMPOSER |

  @android @ios @FR-11.3 @FR-11.16
  Scenario: A user joins a private room with its invite code in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.codeAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "ROOMS_TAB"
    Then I should be on "RoomListPage" page
    When I tap on "JOIN_WITH_CODE"
    Then I should be on "JoinWithCodePage" page
    When I send "${chat.inviteCode}" to "CODE"
    And I tap on "JOIN"
    Then I should be on "RoomPage" page
    And I verify page for following items
      | COMPOSER |
    When I tap on "BACK"
    Then I should be on "RoomListPage" page
    And I verify page for following items
      | CLUB |

  @web @FR-11.14
  Scenario: Opening a room clears its unread counter
    Given I open "/login?next=/rooms"
    Then I should be on "LogInPage" page
    When I send "${chat.unreadWebEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomListPage" page
    And I verify page for following items
      | UNREAD_ROOM  |
      | UNREAD_COUNT |
    When I tap on "UNREAD_ROOM"
    Then "UNREAD_COUNT" should not be visible

  @android @ios @FR-11.14
  Scenario: Opening a room clears its unread counter in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${chat.unreadAppEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "ROOMS_TAB"
    Then I should be on "RoomListPage" page
    And I verify page for following items
      | UNREAD_ROOM  |
      | UNREAD_COUNT |
    When I tap on "UNREAD_ROOM"
    Then I should be on "RoomPage" page
    When I tap on "BACK"
    Then I should be on "RoomListPage" page
    And "UNREAD_COUNT" should not be visible
