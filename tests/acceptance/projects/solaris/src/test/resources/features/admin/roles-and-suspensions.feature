@web
Feature: Roles and suspensions
  On a user's page in the admin panel (W-ADMIN-03, web only) an Admin changes the user's role
  (FR-04.3) and suspends them with a reason, until a date or until lifted, and lifts the suspension
  (FR-04.4); the page lists every role change and suspension with who made it and when (FR-04.5).
  While suspended, the user's login shows the suspended screen (FR-02.10). Uses the seeded Admin and
  two seeded demo users (yarn db:reset), opened by their seeded ids: demo07 (role change) and demo08
  (suspension). Every scenario puts the user back as it found them.

  # The admin panel comes with #150 (AdminUserPage, with the history entries' ids).
  @pending @FR-04.3 @FR-04.5
  Scenario: An Admin makes a user a Moderator, and the history lists it
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "admin@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin/users/01900000-0000-7000-8000-000000000107"
    Then I should be on "AdminUserPage" page
    When I tap on "CHANGE_ROLE"
    Then I should be on "ChangeRoleDialog" page
    When I tap on "ROLE_MODERATOR"
    And I tap on "CONFIRM"
    Then I verify page for following items
      | ROLE_CHANGED                       |
      | AdminUserPage.HISTORY_ROLE_CHANGED |
    When I use "AdminUserPage" page
    And I tap on "CHANGE_ROLE"
    Then I should be on "ChangeRoleDialog" page
    When I tap on "ROLE_USER"
    And I tap on "CONFIRM"
    Then I verify page for following items
      | ROLE_CHANGED |

  # The admin panel comes with #150 (AdminUserPage, with the history entries' ids).
  @pending @FR-04.4 @FR-04.5 @FR-02.10
  Scenario: A suspended user sees the suspended screen until an Admin lifts the suspension
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "admin@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin/users/01900000-0000-7000-8000-000000000108"
    Then I should be on "AdminUserPage" page
    When I tap on "SUSPEND"
    Then I should be on "SuspendDialog" page
    When I send "Acceptance check: suspended by the acceptance tests." to "REASON"
    And I tap on "UNTIL_LIFTED"
    And I tap on "CONFIRM"
    Then I verify page for following items
      | SUSPENDED                       |
      | AdminUserPage.LIFT_SUSPENSION   |
      | AdminUserPage.HISTORY_SUSPENDED |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo08@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "SuspendedPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "admin@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/admin/users/01900000-0000-7000-8000-000000000108"
    Then I should be on "AdminUserPage" page
    When I tap on "LIFT_SUSPENSION"
    Then I should be on "LiftSuspensionDialog" page
    When I send "Acceptance check: lifted by the acceptance tests." to "REASON"
    And I tap on "CONFIRM"
    Then I verify page for following items
      | LIFTED                       |
      | AdminUserPage.SUSPEND        |
      | AdminUserPage.HISTORY_LIFTED |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "demo08@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
