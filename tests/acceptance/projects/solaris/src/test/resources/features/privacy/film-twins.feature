Feature: Ratings for film twins
  A user decides on the privacy settings whether their ratings help other users find film twins; it
  is on for a new account (FR-02.12; M-PRIVACY-01 in the app, W-PRIVACY-01 on the web). Each change
  is saved at once. Each platform uses its own seeded demo account (yarn db:reset): demo10 on the
  web, demo09 in the app; every scenario turns the switch off and on again. The web scenario that
  checks another user's list uses demo17, who opts out, and demo18, a twin of theirs (one taste
  group); demo17 turns the switch on again at its end. In the app each scenario needs a fresh app
  (logged out).

  @web @FR-02.12
  Scenario: Turning "Use my ratings for film twins" off and on again is saved each time
    Given I open "/settings/privacy"
    Then I should be on "LogInPage" page
    When I send "demo10@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "PrivacyPage" page
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I verify page for following items
      | SAVED |
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I verify page for following items
      | SAVED                 |
      | USE_RATINGS_FOR_TWINS |

  @android @ios @FR-02.12
  Scenario: Turning "Use my ratings for film twins" off and on again in the app
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "demo09@solaris.test" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "PRIVACY"
    Then I should be on "PrivacyPage" page
    When I scroll to "USE_RATINGS_FOR_TWINS"
    And I tap on "USE_RATINGS_FOR_TWINS"
    Then I should be on "PrivacyPage" page
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I should be on "PrivacyPage" page
    And I verify page for following items
      | USE_RATINGS_FOR_TWINS |

  @web @FR-02.12 @FR-09.2
  Scenario: A user who turns "Use my ratings for film twins" off leaves other users' twin lists at once
    Given I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.optOutEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    When I open "/settings/privacy"
    Then I should be on "PrivacyPage" page
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I verify page for following items
      | SAVED |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.optOutTwinEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    # The list is loaded before the absence is checked, which would pass at once on an empty page.
    And I verify page for following items
      | TWIN |
    And "TWIN_DEMO17" should not be visible
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/settings/privacy"
    Then I should be on "LogInPage" page
    When I send "${twins.optOutEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "PrivacyPage" page
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I verify page for following items
      | SAVED |
    When I open "/settings/account"
    Then I should be on "AccountPage" page
    And I verify page for following items
      | EMAIL |
    When I tap on "LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/login?next=/twins"
    Then I should be on "LogInPage" page
    When I send "${twins.optOutTwinEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmTwinsPage" page
    And I verify page for following items
      | TWIN_DEMO17 |
