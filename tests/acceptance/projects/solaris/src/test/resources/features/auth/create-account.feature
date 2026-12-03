Feature: Create account
  A visitor creates an account with e-mail, username and password and is asked to verify the
  e-mail (FR-01.1–FR-01.3; web W-AUTH-03 → W-AUTH-04, app M-AUTH-02 → M-AUTH-03). Running it again
  is fine: a new registration with the same unverified e-mail replaces the pending account, and its
  username counts as free (identity spec, section 6).

  @web @FR-01.1
  Scenario: A new visitor creates an account on the web and is asked to check their inbox
    Given I open "/register"
    Then I should be on "CreateAccountPage" page
    When I send "${signup.email}" to "EMAIL"
    And I send "${signup.username}" to "USERNAME"
    And I send "${signup.password}" to "PASSWORD"
    And I tap on "CREATE_ACCOUNT"
    Then I should be on "CheckInboxPage" page

  @web @FR-01.2 @FR-01.3
  Scenario: Invalid fields are explained before anything is sent
    Given I open "/register"
    Then I should be on "CreateAccountPage" page
    When I send "${signup.badEmail}" to "EMAIL"
    And I send "${signup.badUsername}" to "USERNAME"
    And I send "${signup.shortPassword}" to "PASSWORD"
    And I tap on "CREATE_ACCOUNT"
    Then I verify page for following items
      | EMAIL_ERROR    |
      | USERNAME_ERROR |
      | PASSWORD_ERROR |

  @android @ios @FR-01.1
  Scenario: A new account in the app waits for the e-mail to be verified
    Given I should be on "WelcomePage" page
    When I tap on "CREATE_ACCOUNT"
    Then I should be on "CreateAccountPage" page
    When I send "${signup.email}" to "EMAIL"
    And I send "${signup.username}" to "USERNAME"
    And I send "${signup.password}" to "PASSWORD"
    And I tap on "CREATE_ACCOUNT"
    Then I should be on "CheckInboxPage" page
    And I verify page for following items
      | RESEND |
      | LOG_IN |
