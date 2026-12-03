@web
Feature: Blocked users
  A logged-in user sees the users they blocked and can unblock them (FR-02.7). Uses a seeded
  demo user (yarn db:reset).

  @FR-02.7
  Scenario: A guest who opens Blocked users logs in and lands back on it
    Given I open "/settings/blocked"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "BlockedUsersPage" page
