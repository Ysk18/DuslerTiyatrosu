Feature: Privacy settings
  A logged-in user chooses who sees their cinema and each of its sections, and whether their
  ratings help find film twins (FR-02.3, FR-02.12); in the app they also preview their cinema as
  others see it (FR-02.4). A private profile previews as the one "not found" screen. Uses the
  seeded demo account (yarn db:reset). The app scenario needs a fresh app (logged out) and puts
  the profile back to Public at the end.

  @web @FR-02.3
  Scenario: A guest who opens Privacy logs in and sees every level
    Given I open "/settings/privacy"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "PrivacyPage" page
    And I verify page for following items
      | PROFILE               |
      | DIARY                 |
      | REVIEWS               |
      | LISTS                 |
      | WATCHLIST             |
      | STATS                 |
      | USE_RATINGS_FOR_TWINS |

  # Needs #147: the app's Profile tab (HomePage.PROFILE_TAB) and SettingsPage.
  @android @ios @pending @FR-02.3 @FR-02.4
  Scenario: A private profile limits every section and previews as "not found"
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    When I tap on "SETTINGS"
    Then I should be on "SettingsPage" page
    When I tap on "PRIVACY"
    Then I should be on "PrivacyPage" page
    When I tap on "PROFILE_PRIVATE"
    Then I verify page for following items
      | DIARY_EXPLAIN |
    When I tap on "PREVIEW_VISITOR"
    Then I should be on "ProfilePreviewPage" page
    And I verify page for following items
      | SENTENCE  |
      | NOT_FOUND |
    When I tap on "EXIT"
    Then I should be on "PrivacyPage" page
    When I tap on "PROFILE_PUBLIC"
    Then I should be on "PrivacyPage" page
