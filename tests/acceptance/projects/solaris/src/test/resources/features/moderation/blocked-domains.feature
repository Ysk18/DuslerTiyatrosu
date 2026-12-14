@web
Feature: Blocked domains
  Moderators and Admins block a domain, and its subdomains, in new content and allow it again
  (FR-15.3, FR-15.9; W-MOD-07, web only). Uses the seeded Moderator and the seeded blocked domain
  tix-free.example (yarn db:reset). The domain a scenario blocks is allowed again in the same
  scenario.

  @FR-15.3
  Scenario: Something that is not a domain is refused with the reason
    Given I open "/login?next=/moderation/domains"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "BlockedDomainsPage" page
    And I verify page for following items
      | SEEDED_DOMAIN |
    When I send "${moderation.notADomain}" to "DOMAIN"
    And I tap on "ADD"
    Then I verify page for following items
      | ERROR |

  @FR-15.3 @FR-15.9
  Scenario: A Moderator blocks a domain and allows it again
    Given I open "/login?next=/moderation/domains"
    Then I should be on "LogInPage" page
    When I send "${moderation.moderatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "BlockedDomainsPage" page
    When I send "${moderation.newDomain}" to "DOMAIN"
    And I tap on "ADD"
    Then I verify page for following items
      | STATUS |
    When I tap on "REMOVE"
    Then I verify page for following items
      | REMOVE_DIALOG |
    When I tap on "REMOVE_CONFIRM"
    Then I verify page for following items
      | STATUS        |
      | SEEDED_DOMAIN |
