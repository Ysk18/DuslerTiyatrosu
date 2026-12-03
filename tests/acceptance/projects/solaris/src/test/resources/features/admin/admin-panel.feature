@web
Feature: Admin panel
  The admin panel is for Admins only (FR-04.1) and on the web only (FR-04.8): an Admin sees the
  platform statistics and the user list; anyone else gets the ordinary "Page not found", so the
  area does not show that it exists. Uses the seeded demo accounts (yarn db:reset).

  @FR-04.1 @FR-04.7
  Scenario: An Admin opens the admin panel and sees the statistics
    Given I open "/login"
    Then I should be on "LoginPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin"
    Then I should be on "AdminStatisticsPage" page
    And I verify page for following items
      | USERS_COUNT   |
      | REPORTS_COUNT |

  @FR-04.1
  Scenario: A user who is not an Admin gets "Page not found"
    Given I open "/login"
    Then I should be on "LoginPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin"
    Then I should be on "NotFoundPage" page

  @FR-04.2
  Scenario: An Admin finds a user and opens their page
    Given I open "/login"
    Then I should be on "LoginPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin/users?q=ada"
    Then I should be on "AdminUsersPage" page
    When I tap on "ROW_ADA"
    Then I should be on "AdminUserPage" page
    And I verify page for following items
      | CHANGE_ROLE |
