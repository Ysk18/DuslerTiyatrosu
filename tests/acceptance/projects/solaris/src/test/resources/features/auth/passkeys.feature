Feature: Passkeys
  A logged-in user adds passkeys in the account settings and logs in with one on the web, without
  typing an e-mail (FR-01.16, identity auth spec section 31; W-AUTH-02, W-ACCOUNT-01,
  W-ACCOUNT-03). The app has no passkey screens.

  The ceremony needs an authenticator: the browser's own passkey dialog cannot be driven by
  Selenium, and framework-core has no WebAuthn virtual authenticator yet (Chrome's
  HasVirtualAuthenticator would provide one). Until it has, the scenarios that add, use or remove a
  passkey are @pending and checked by hand (the steps are in the auth-passkey PR). The others check
  what Solaris shows around the ceremony. Passkeys need a host name: open the site at
  http://localhost:8080, not 127.0.0.1. Uses a seeded demo user (yarn db:reset).

  @web @FR-01.16
  Scenario: Log in offers a passkey
    Given I open "/login"
    Then I should be on "LogInPage" page
    And I verify page for following items
      | PASSKEY |
      | EMAIL   |

  @web @FR-01.16
  Scenario: The account page has a PASSKEYS group with Add a passkey
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | PASSKEYS    |
      | ADD_PASSKEY |

  # Pending: needs a WebAuthn virtual authenticator in framework-core (see the feature description).
  @web @FR-01.16 @pending
  Scenario: Add a passkey and give it a name
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "ADD_PASSKEY"
    Then I should be on "AddPasskeyDialog" page
    And I should be on "NamePasskeyDialog" page
    When I send "Work laptop" to "NAME"
    And I tap on "SAVE"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | PASSKEY        |
      | REMOVE_PASSKEY |

  # Pending: needs a WebAuthn virtual authenticator in framework-core (see the feature description).
  @web @FR-01.16 @pending
  Scenario: Log in with a passkey, without an e-mail
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I tap on "PASSKEY"
    Then I should be on "HomePage" page

  # Pending: needs a WebAuthn virtual authenticator in framework-core (see the feature description).
  @web @FR-01.16 @pending
  Scenario: Removing a passkey asks first
    Given I open "/settings/account"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "AccountPage" page
    When I tap on "REMOVE_PASSKEY"
    Then I should be on "RemovePasskeyDialog" page
    When I tap on "CANCEL"
    Then I should be on "AccountPage" page
    When I tap on "REMOVE_PASSKEY"
    Then I should be on "RemovePasskeyDialog" page
    When I tap on "REMOVE"
    Then I should be on "AccountPage" page
