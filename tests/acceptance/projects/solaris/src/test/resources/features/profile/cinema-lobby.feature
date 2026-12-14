Feature: My cinema lobby
  Every profile is a cinema lobby with the profile photo, name, username, bio, the four favorite
  frames and the sections as tabs (FR-07.1). The web reaches it from the account menu in the header,
  the app from the Profile tab (FR-07.9); a profile without a photo shows a default image (FR-07.4).
  Uses seeded demo users (yarn db:reset); nothing here changes the account. In the app each
  scenario needs a fresh app (logged out).

  @web @smoke @FR-07.1 @FR-07.9
  Scenario: The account menu leads to my own cinema with its lobby
    Given I open "/login"
    Then I should be on "LogInPage" page
    When I send "${profile.webOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "HeaderMenu.USER_MENU"
    And I tap on "HeaderMenu.MY_CINEMA"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | NAME          |
      | USERNAME      |
      | BIO           |
      | CHANGE_PHOTO  |
      | WATCHED_TAB   |
      | DIARY_TAB     |
      | WATCHLIST_TAB |
      | LISTS_TAB     |

  @web @FR-07.4
  Scenario: A cinema without a profile photo shows the default image
    Given I open "/u/${profile.visitedUsername}"
    Then I should be on "VisitedCinemaPage" page
    And I verify page for following items
      | PHOTO    |
      | NAME     |
      | USERNAME |

  @android @ios @smoke @FR-07.1 @FR-07.9
  Scenario: The Profile tab opens my own cinema with its lobby
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | NAME           |
      | PHOTO          |
      | CHANGE_PHOTO   |
      | EDIT_FAVORITES |
      | FAVORITE_1     |
      | FAVORITE_2     |
      | FAVORITE_3     |
      | FAVORITE_4     |
      | WATCHED_TAB    |
      | LISTS_TAB      |

  # Pending: the @username and bio in the app's lobby come with #164 (open).
  @android @ios @pending @FR-07.1
  Scenario: My cinema in the app shows my username and bio
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${profile.appOwnerEmail}" to "EMAIL"
    And I send "${profile.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | NAME       |
      | USERNAME   |
      | BIO        |
      | EDIT_ABOUT |
