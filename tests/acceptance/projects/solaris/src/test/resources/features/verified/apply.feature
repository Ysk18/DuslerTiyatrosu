Feature: Apply for the blue tick
  A film club, cinema, festival or critic applies for the blue tick and then sees the application's
  status (FR-03.1, FR-03.2; M-VERIFIED-02 to 04 in the app, W-VERIFIED-01 to 03 on the web). An
  Admin rejects an application with a note, and the applicant sees it (FR-04.6, FR-03.2; W-ADMIN-08,
  web only). Uses seeded demo accounts: demo14 applies on the web, demo15 in the app, and the Admin
  rejects ece's seeded application. Applications and decisions stay, so run yarn db:reset before
  running these again. In the app each scenario needs a fresh app (logged out).

  @web @FR-03.1 @FR-03.2
  Scenario: A user applies for the blue tick and sees it pending
    Given I open "/login?next=/settings/verified"
    Then I should be on "LogInPage" page
    When I send "${verified.webApplicantEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "VerifiedIntroPage" page
    When I tap on "APPLY"
    Then I should be on "VerificationFormPage" page
    When I tap on "TYPE_FILM_CLUB"
    And I send "${verified.description}" to "DESCRIPTION"
    And I send "${verified.link}" to "LINK"
    And I tap on "SEND"
    Then I should be on "VerificationStatusPage" page
    And I verify page for following items
      | PENDING |
    And "APPLY_AGAIN" should not be visible

  @android @ios @FR-03.1 @FR-03.2
  Scenario: A user applies for the blue tick in the app and sees it pending
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${verified.appApplicantEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "VERIFIED_ACCOUNT"
    Then I should be on "VerifiedIntroPage" page
    When I tap on "APPLY"
    Then I should be on "VerificationFormPage" page
    When I tap on "TYPE_FILM_CLUB"
    And I send "${verified.description}" to "DESCRIPTION"
    And I send "${verified.link}" to "LINK"
    And I tap on "SEND"
    Then I should be on "VerificationStatusPage" page
    And I verify page for following items
      | PENDING |

  @android @ios @FR-03.1 @FR-03.2
  Scenario: In the app a too short description is refused before sending, and Back leads to Settings
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${verified.appBackEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "VERIFIED_ACCOUNT"
    Then I should be on "VerifiedIntroPage" page
    When I tap on "APPLY"
    Then I should be on "VerificationFormPage" page
    When I tap on "TYPE_FILM_CLUB"
    And I send "${verified.link}" to "LINK"
    And I send "${verified.shortDescription}" to "DESCRIPTION"
    And I tap on "SEND"
    Then I verify page for following items
      | DESCRIPTION_ERROR |
    When I send "${verified.description}" to "DESCRIPTION"
    And I tap on "SEND"
    Then I should be on "VerificationStatusPage" page
    And I verify page for following items
      | PENDING |
    When I tap on "BACK"
    Then I should be on "SettingsPage" page

  @web @FR-04.6 @FR-03.2
  Scenario: An Admin rejects an application with a note, and the applicant reads it
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${admin.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "${verified.pendingApplicationPath}"
    Then I should be on "VerificationRequestsPage" page
    When I tap on "REJECT"
    And I send "${verified.rejectionNote}" to "NOTE"
    And I tap on "REJECT_CONFIRM"
    Then I verify page for following items
      | REJECTED_TOAST |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/settings/verified"
    Then I should be on "LogInPage" page
    When I send "${verified.pendingEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "VerificationStatusPage" page
    And I verify page for following items
      | NOT_APPROVED |
      | REASON       |
      | APPLY_AGAIN  |
