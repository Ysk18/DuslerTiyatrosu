Feature: Remove a blue tick
  An Admin removes a user's blue tick with a reason on the user's admin page (FR-03.5; W-ADMIN-03,
  W-ADMIN-07, web only), the page's history lists it (FR-04.5), and the user reads the reason on
  their status card and may apply again (FR-03.2; W-VERIFIED-03). Uses deniz, the seeded approved
  critic, opened by the seeded id. The tick stays removed, so run yarn db:reset before running this
  again.

  @web @FR-03.5 @FR-03.2 @FR-04.5
  Scenario: An Admin removes a blue tick with a reason, and the user reads it
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "${verified.approvedUserPath}"
    Then I should be on "AdminUserPage" page
    When I tap on "REVOKE_BLUE_TICK"
    Then I should be on "RevokeDialog" page
    When I send "${verified.revocationReason}" to "REASON"
    And I tap on "CONFIRM"
    Then I verify page for following items
      | REVOKED                       |
      | AdminUserPage.HISTORY_REVOKED |
    And "AdminUserPage.REVOKE_BLUE_TICK" should not be visible
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/settings/verified"
    Then I should be on "LogInPage" page
    When I send "${verified.approvedEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "VerificationStatusPage" page
    And I verify page for following items
      | BLUE_TICK_REMOVED |
      | REASON            |
      | APPLY_AGAIN       |
