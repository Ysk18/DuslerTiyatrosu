Feature: Sign in with Google
  Google's own sign-in window cannot be driven by Selenium or Appium (Google refuses automated
  browsers), so these scenarios check what Solaris shows around it: the Google button on the entry
  screens and the Google row in the account settings (T-01, identity auth spec section 27). The
  sign-in itself is checked by hand (the steps are in the auth-google PR). Needs Google configured:
  GOOGLE_CLIENT_IDS in the dev container and the web client id in apps/web/env.public.json, as
  committed.

  @web @T-01
  Scenario: Log in offers Google before e-mail
    Given I open "/login"
    Then I should be on "LogInPage" page
    And I verify page for following items
      | GOOGLE |
      | EMAIL  |

  @web @T-01
  Scenario: Create account offers Google before e-mail
    Given I open "/register"
    Then I should be on "CreateAccountPage" page
    And I verify page for following items
      | GOOGLE |
      | EMAIL  |

  @android @ios @T-01
  Scenario: Welcome offers Continue with Google
    Then I should be on "WelcomePage" page
    And I verify page for following items
      | GOOGLE         |
      | LOG_IN         |
      | CREATE_ACCOUNT |

  @android @ios @T-01
  Scenario: Create account offers Continue with Google
    Then I should be on "WelcomePage" page
    When I tap on "CREATE_ACCOUNT"
    Then I should be on "CreateAccountPage" page
    And I verify page for following items
      | GOOGLE |

  @web @T-01
  Scenario: An account without Google can connect one
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | GOOGLE         |
      | CONNECT_GOOGLE |
