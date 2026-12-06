Feature: Profile photo
  The owner changes their profile photo from the lobby: on the web the photo is a button that opens
  the file picker, in the app it opens a sheet to choose from the library or take a photo
  (FR-07.4; W-PROFILE-02, M-PROFILE-03). Picking and uploading a file goes through the system
  picker, which the generic steps cannot drive, so these scenarios stop at the choice. The seeded
  demo users (yarn db:reset) have no photo, so they show the default image. In the app each
  scenario needs a fresh app (logged out).

  @web @FR-07.4
  Scenario: The owner without a photo sees the default image and can change it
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
      | CHANGE_PHOTO  |
      | DEFAULT_PHOTO |

  @android @ios @FR-07.4
  Scenario: Tapping the photo offers the library and the camera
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
      | PHOTO |
    When I tap on "CHANGE_PHOTO"
    Then I should be on "ProfilePhotoPage" page
    And I verify page for following items
      | LIBRARY |
      | CAMERA  |
