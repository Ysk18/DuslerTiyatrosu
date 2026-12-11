@web
Feature: Chat rooms
  Users find public rooms and join them, join private rooms with an invite code, create rooms and
  write in them (FR-11.1 to FR-11.4, FR-11.9; W-CHAT-01 to W-CHAT-08 on the web). The rooms come from
  db/seed/091_chat_demo_acceptance.sql: run `yarn db:reset` before a run, because joining and
  writing change them.

  @FR-11.2 @FR-11.4 @FR-11.9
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

  @FR-11.3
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

  @FR-11.1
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

  @FR-11.1 @FR-03.6
  Scenario: Only a verified account can create a public room
    Given I open "/login?next=/rooms/new"
    Then I should be on "LogInPage" page
    When I send "${chat.creatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "CreateRoomPage" page
    When I send "${chat.publicNewRoomName}" to "NAME"
    And I tap on "PUBLIC"
    And I tap on "CREATE"
    Then I verify page for following items
      | ERROR  |
      | CREATE |
