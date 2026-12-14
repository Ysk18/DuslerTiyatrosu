@web
Feature: Word lists
  Moderators and Admins keep the Turkish and English word lists the filter uses: a word or phrase
  is added as Flag (published and sent to the queue) or Block (refused with a reason), and removed
  again (FR-15.1, FR-15.9; W-MOD-06, web only). Uses the seeded Moderator and the seeded lists
  (db/seed/080_moderation_demo_lists.sql, yarn db:reset). The word a scenario adds is removed in
  the same scenario.

  @FR-15.9
  Scenario: A word already on the list is refused and its entry is highlighted
    Given I open "/login?next=/moderation/words/en"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "WordListsPage" page
    When I send "${moderation.seededWord}" to "WORD"
    And I tap on "ADD"
    Then I verify page for following items
      | ERROR             |
      | HIGHLIGHTED_ENTRY |

  @FR-15.1 @FR-15.9
  Scenario: A Moderator adds a word as Block and removes it again
    Given I open "/login?next=/moderation/words/en"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "WordListsPage" page
    When I send "${moderation.newWord}" to "WORD"
    And I tap on "BLOCK"
    And I tap on "ADD"
    Then I verify page for following items
      | STATUS            |
      | HIGHLIGHTED_ENTRY |
    When I send "${moderation.newWord}" to "SEARCH"
    And I tap on "REMOVE"
    Then I verify page for following items
      | REMOVE_DIALOG |
    When I tap on "REMOVE_CONFIRM"
    Then I verify page for following items
      | STATUS |
    And "REMOVE" should not be visible

  @FR-15.9
  Scenario: Cancel keeps the word
    Given I open "/login?next=/moderation/words/en"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "WordListsPage" page
    When I send "${moderation.seededWord}" to "SEARCH"
    And I tap on "REMOVE"
    Then I verify page for following items
      | REMOVE_DIALOG |
    When I tap on "REMOVE_CANCEL"
    Then "REMOVE_DIALOG" should not be visible
    And I verify page for following items
      | FIRST_ENTRY |
