@android @ios @FR-01.1
Feature: Create account
  A new user creates an account with e-mail, username and password and is asked to verify the
  e-mail (FR-01.1, M-AUTH-02 → M-AUTH-03). Running it again is safe: a new registration with the
  same unverified e-mail replaces the pending account.

  Scenario: A new account waits for the e-mail to be verified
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
