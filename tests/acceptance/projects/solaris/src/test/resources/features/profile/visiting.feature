@web
Feature: Visiting a cinema
  Anyone can open another user's cinema at /u/username and sees its lobby without the owner's
  controls, only as the owner's privacy levels allow: a hidden or unknown cinema answers "not
  found" (FR-07.8, FR-02.4, FR-02.5). Web only: the app has no way to open someone else's cinema
  without seeded reviews or lists yet. Uses seeded demo users (yarn db:reset), which are public;
  the private-profile scenario puts the profile back to Public at the end.

  @FR-07.8
  Scenario: A guest opens a public cinema and sees its lobby
    # A visited cinema leaves out empty sections (W-PROFILE-01); the seeded user has no lists.
    Given I open "/u/${profile.visitedUsername}"
    Then I should be on "VisitedCinemaPage" page
    And I verify page for following items
      | NAME               |
      | USERNAME           |
      | PHOTO              |
      | WATCHED_TAB        |
      | HeaderMenu.LOG_IN  |
    And "HeaderMenu.USER_MENU" should not be visible
    And "MyCinemaPage.EDIT_ABOUT" should not be visible
    And "MyCinemaPage.CHANGE_PHOTO" should not be visible

  @FR-07.8
  Scenario: A signed-in user who opens someone else's cinema gets the visitor's view
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.visitorEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/u/${profile.visitedUsername}"
    Then I should be on "VisitedCinemaPage" page
    And I verify page for following items
      | NAME     |
      | USERNAME |
    And "MyCinemaPage.EDIT_ABOUT" should not be visible
    And "MyCinemaPage.CHANGE_PHOTO" should not be visible

  @FR-07.8 @FR-02.5
  Scenario: An unknown username answers "Cinema not found"
    Given I open "/u/${profile.unknownUsername}"
    Then I should be on "CinemaNotFoundPage" page
    And "VisitedCinemaPage.NAME" should not be visible

  @FR-07.8 @FR-02.4 @FR-02.5 @resets-privacy
  Scenario: A private cinema answers "Cinema not found" to a guest
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.privateOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/settings/privacy"
    Then I should be on "PrivacyPage" page
    When I tap on "PROFILE_PRIVATE"
    Then I verify page for following items
      | SAVED |
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.LOG_OUT"
    Then I should be on "WelcomePage" page
    When I open "/u/${profile.privateOwnerUsername}"
    Then I should be on "CinemaNotFoundPage" page
    And "VisitedCinemaPage.NAME" should not be visible
    When I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.privateOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I open "/settings/privacy"
    Then I should be on "PrivacyPage" page
    When I tap on "PROFILE_PUBLIC"
    Then I verify page for following items
      | SAVED |
