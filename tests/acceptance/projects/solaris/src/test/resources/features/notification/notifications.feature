Feature: Notifications
  A signed-in user sees how many notifications are unread on the bell, opens the latest ones, marks
  them all read and opens one where it can be acted on (FR-12.1, FR-12.4, FR-12.9; W-NOTIF-01 and
  W-NOTIF-02 on the web, M-HOME-01's bell and M-NOTIF-01 in the app). Uses the unread notices of
  db/seed/096_notification_demo_acceptance.sql: firat on the web and baran in the app each moderate
  a chat acceptance room and have "You're now a room moderator in a room" and a removed review. The
  scenarios mark them read, so run yarn db:reset before running them again.

  @web @FR-12.1 @FR-12.4 @FR-12.9
  Scenario: The bell counts the unread notices, and a notice opens its room
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${notification.webEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    And I verify page for following items
      | BELL       |
      | BELL_COUNT |
    When I tap on "BELL"
    Then I should be on "NotificationDropdown" page
    And I verify page for following items
      | ROOM_MODERATOR  |
      | CONTENT_REMOVED |
      | MARK_ALL_READ   |
    When I tap on "SEE_ALL"
    Then I should be on "NotificationsPage" page
    And I verify page for following items
      | ROOM_MODERATOR  |
      | CONTENT_REMOVED |
      | UNREAD_COUNT    |
    When I tap on "MARK_ALL_READ"
    Then "MARK_ALL_READ" should not be visible
    When I tap on "UNREAD_TAB"
    Then I verify page for following items
      | ALL_CAUGHT_UP |
    When I tap on "ALL_TAB"
    And I tap on "ROOM_MODERATOR"
    Then I should be on "ChatRoomsPage" page
    And I verify page for following items
      | ROOM_NAME |

  @android @ios @FR-12.1 @FR-12.4 @FR-12.9
  Scenario: The bell opens the notification center, and a notice opens its room in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${notification.appEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "BELL"
    Then I should be on "NotificationsPage" page
    And I verify page for following items
      | ROOM_MODERATOR  |
      | CONTENT_REMOVED |
      | MARK_ALL_READ   |
    When I tap on "MARK_ALL_READ"
    Then "MARK_ALL_READ" should not be visible
    When I tap on "ROOM_MODERATOR"
    Then I should be on "ChatRoomsPage" page
