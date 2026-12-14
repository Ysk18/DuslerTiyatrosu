Feature: Forgotten password
  A user who forgot their password asks for a reset link by e-mail and sets a new password with it
  (FR-01.12; M-AUTH-07 → M-AUTH-03 in the app, W-AUTH-05 → W-AUTH-04 → W-AUTH-08 on the web). The
  answer is the same whether or not the address has an account. The link itself only arrives by
  e-mail, so a scenario cannot open a valid one: the reset page is checked with a link that is not
  valid, which answers like an expired or used one. Uses the seeded demo account (yarn db:reset);
  nothing here changes it.

  @web @FR-01.12
  Scenario Outline: Asking for a reset link always says to check the inbox (<account>)
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I tap on "FORGOT_PASSWORD"
    Then I should be on "ForgotPasswordPage" page
    When I send "<email>" to "EMAIL"
    And I tap on "SEND_LINK"
    Then I should be on "CheckInboxPage" page

    Examples:
      | account                | email                   |
      | an existing account    | ${login.email}          |
      | an address without one | no-account@solaris.test |

  @web @FR-01.12 @FR-01.17
  Scenario: An address that is not an e-mail is explained before anything is sent
    Given I open "/forgot-password"
    Then I should be on "ForgotPasswordPage" page
    When I send "${signup.badEmail}" to "EMAIL"
    And I tap on "SEND_LINK"
    Then I verify page for following items
      | EMAIL_ERROR |

  @web @FR-01.12
  Scenario: A reset link that is not valid offers a new one
    Given I open "/reset-password#token=acceptance-not-a-real-token"
    Then I should be on "ResetPasswordPage" page
    When I send "${signup.password}" to "NEW_PASSWORD"
    And I tap on "SAVE_PASSWORD"
    Then I verify page for following items
      | SEND_NEW_LINK |
    When I tap on "SEND_NEW_LINK"
    Then I should be on "ForgotPasswordPage" page

  @web @FR-01.12 @FR-01.17
  Scenario: A new password that is too short is explained and keeps the link usable
    Given I open "/reset-password#token=acceptance-not-a-real-token"
    Then I should be on "ResetPasswordPage" page
    When I send "${signup.shortPassword}" to "NEW_PASSWORD"
    And I tap on "SAVE_PASSWORD"
    Then I verify page for following items
      | NEW_PASSWORD_ERROR |
      | SAVE_PASSWORD      |

  @web @FR-01.12
  Scenario: The reset address without a link says the link has expired
    Given I open "/reset-password"
    Then I should be on "ResetPasswordPage" page
    And I verify page for following items
      | SEND_NEW_LINK |

  @android @ios @FR-01.12
  Scenario: A user asks for a reset link from Log in and is told to check their inbox
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I tap on "FORGOT_PASSWORD"
    Then I should be on "ForgotPasswordPage" page
    When I send "${login.email}" to "EMAIL"
    And I tap on "SEND_LINK"
    Then I should be on "CheckInboxPage" page
    And I verify page for following items
      | RESEND |

  @android @ios @FR-01.12 @FR-01.17
  Scenario: An address that is not an e-mail is explained in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I tap on "FORGOT_PASSWORD"
    Then I should be on "ForgotPasswordPage" page
    When I send "${signup.badEmail}" to "EMAIL"
    And I tap on "SEND_LINK"
    Then I verify page for following items
      | EMAIL_ERROR |
