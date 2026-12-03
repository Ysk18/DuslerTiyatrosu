@android @ios @FR-02.3 @FR-02.4
Feature: Privacy settings
  A user chooses who sees their cinema and previews it as others see it (FR-02.3, FR-02.4,
  M-PRIVACY-01, M-PRIVACY-02). A private profile previews as the one "not found" screen. Uses the
  seeded demo account (yarn db:reset) and puts its profile back to Public at the end. Each scenario
  needs a fresh app (logged out).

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
