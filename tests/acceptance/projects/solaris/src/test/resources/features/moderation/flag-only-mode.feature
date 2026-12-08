@web
Feature: Flag-only mode
  While the word lists are reviewed, an Admin can switch the filter to flag-only mode: nothing is
  refused, every match is published and sent to the queue, and a banner says so on every
  moderation page. Moderators see the mode but cannot change it (FR-15.2; W-MOD-08, web only).
  Uses the seeded Admin and Moderator (yarn db:reset). The Admin scenario turns the mode off again.

  @FR-15.2
  Scenario: An Admin turns flag-only mode on after a confirmation and off from the banner
    Given I open "/login?next=/moderation/settings"
    Then I should be on "LogInPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "ModerationSettingsPage" page
    When I tap on "SWITCH"
    Then I verify page for following items
      | TURN_ON_DIALOG |
    When I tap on "TURN_ON"
    Then I verify page for following items
      | BANNER    |
      | SWITCH_ON |
    When I tap on "BANNER_TURN_OFF"
    Then "BANNER" should not be visible
    And "SWITCH_ON" should not be visible

  @FR-15.2
  Scenario: A Moderator sees the mode but cannot change it
    Given I open "/login?next=/moderation/settings"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "ModerationSettingsPage" page
    And I verify page for following items
      | READ_ONLY |
      | STATE     |
    When I tap on "SWITCH"
    Then "TURN_ON_DIALOG" should not be visible
