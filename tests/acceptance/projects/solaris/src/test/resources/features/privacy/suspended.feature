Feature: Suspended account
  While an account is suspended, Solaris refuses it with "account suspended": logging in shows the
  suspended screen instead of Home, whose only action is to log out (FR-02.10; M-AUTH-08 in the
  app, W-AUTH-09 on the web). On the web this is checked together with the Admin's suspension in
  features/admin/roles-and-suspensions.feature. An Admin suspends only on the web, so the app uses
  the seeded account that is suspended until lifted (gizem, yarn db:reset).

  @android @ios @FR-02.10
  Scenario: A suspended account sees the suspended screen and can only log out
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${suspended.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "SuspendedPage" page
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
