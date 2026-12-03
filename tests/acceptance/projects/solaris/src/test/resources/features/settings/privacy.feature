@web
Feature: Privacy settings
  A logged-in user chooses who sees their cinema and each of its sections, and whether their
  ratings help find film twins (FR-02.3, FR-02.12). Uses a seeded demo user (yarn db:reset).

  @FR-02.3
  Scenario: A guest who opens Privacy logs in and sees every level
    Given I open "/settings/privacy"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "PrivacyPage" page
    And I verify page for following items
      | PROFILE               |
      | DIARY                 |
      | REVIEWS               |
      | LISTS                 |
      | WATCHLIST             |
      | STATS                 |
      | USE_RATINGS_FOR_TWINS |
