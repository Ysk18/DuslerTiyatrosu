@web
Feature: Create account
  A visitor creates an account with e-mail, username and password, then verifies the e-mail
  (FR-01.1–FR-01.3). Running it again is fine: an unverified account with the same e-mail is
  replaced, and its username counts as free (identity spec, section 6).

  @FR-01.1
  Scenario: A new visitor creates an account and is asked to check their inbox
    Given I open "/register"
    Then I should be on "CreateAccountPage" page
    When I send "${signup.email}" to "EMAIL"
    And I send "${signup.username}" to "USERNAME"
    And I send "${signup.password}" to "PASSWORD"
    And I tap on "CREATE_ACCOUNT"
    Then I should be on "CheckInboxPage" page

  @FR-01.2 @FR-01.3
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
