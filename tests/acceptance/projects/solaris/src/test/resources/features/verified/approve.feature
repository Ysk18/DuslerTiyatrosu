Feature: Approve a blue tick application
  An Admin approves a pending application (FR-03.3, FR-04.6; W-ADMIN-08, web only), and the blue
  tick then shows next to the user's name on their cinema (FR-03.4; W-PROFILE-01). Uses demo16's
  seeded independent cinema application, 01900000-0000-7000-8000-000000000303. The decision stays,
  so run yarn db:reset before running this again.

  @web @FR-03.3 @FR-03.4 @FR-04.6
  Scenario: An Admin approves an application, and the blue tick shows on the cinema
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "${verified.approveApplicationPath}"
    Then I should be on "VerificationRequestsPage" page
    When I tap on "APPROVE"
    Then I verify page for following items
      | APPROVED_TOAST |
    When I open "/u/${verified.approveUsername}"
    Then I should be on "VisitedCinemaPage" page
    And I verify page for following items
      | VERIFIED |
