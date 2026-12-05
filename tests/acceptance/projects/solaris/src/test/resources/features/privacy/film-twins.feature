Feature: Ratings for film twins
  A user decides on the privacy settings whether their ratings help other users find film twins; it
  is on for a new account (FR-02.12; M-PRIVACY-01 in the app, W-PRIVACY-01 on the web). Each change
  is saved at once. Each platform uses its own seeded demo account (yarn db:reset): demo10 on the
  web, demo09 in the app; every scenario turns the switch off and on again. In the app each scenario
  needs a fresh app (logged out).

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

  # The app's privacy screen comes with #147 (as do SettingsPage, MyCinemaPage and HomePage.PROFILE_TAB).
  @android @ios @pending @FR-02.12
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
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I should be on "PrivacyPage" page
    When I tap on "USE_RATINGS_FOR_TWINS"
    Then I should be on "PrivacyPage" page
    And I verify page for following items
      | USE_RATINGS_FOR_TWINS |
