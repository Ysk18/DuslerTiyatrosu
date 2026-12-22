@web
Feature: Moderation queue
  Text with a word on a Flag list is published and sent to the moderation queue; a Moderator opens
  the item and decides (FR-15.1, FR-15.5, FR-15.6; W-MOD-01, web only). Uses seeded demo users
  (yarn db:reset): demo03 writes a bio with a flagged word ("casino", seeded on the English list),
  and the seeded Moderator dismisses the oldest open item. The bio stays on demo03's account; run
  yarn db:reset before running this again.

  @FR-15.1 @FR-15.5 @FR-15.6
  Scenario: A flagged bio reaches the queue and a Moderator dismisses an item
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${moderation.authorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    When I tap on "EDIT_ABOUT"
    Then I should be on "AboutEditorPage" page
    # demo03 has no display name yet, and the lobby texts are saved only with one (UI-173).
    When I send "${moderation.authorName}" to "NAME"
    And I send "${moderation.flaggedBio}" to "BIO"
    And I tap on "SAVE"
    Then I should be on "MyCinemaPage" page
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/moderation"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "ModerationQueuePage" page
    And I verify page for following items
      | FIRST_ITEM |
    When I tap on "OPEN_FIRST"
    Then I verify page for following items
      | PANEL   |
      | DISMISS |
    When I tap on "DISMISS"
    Then I verify page for following items
      | STATUS |
