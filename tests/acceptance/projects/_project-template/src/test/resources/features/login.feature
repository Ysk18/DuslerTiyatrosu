@example
Feature: Login
  Example feature using only the framework's generic steps.
  Fill in the locators in pages/login/LoginPage.java and pages/home/HomePage.java,
  and the credentials in testdata.properties (or config/local.properties), then run it.

  Scenario: Successful login
    Given I use "LoginPage" page
    Then I verify page for following items
      | USERNAME_FIELD |
      | PASSWORD_FIELD |
      | LOGIN_BUTTON   |
    When I send "${valid.username}" to "USERNAME_FIELD"
    And I send "${valid.password}" to "PASSWORD_FIELD"
    And I tap on "LOGIN_BUTTON"
    Then I should be on "HomePage" page
    And I verify page for following items
      | WELCOME_TEXT  |
      | LOGOUT_BUTTON |

  Scenario: Same login with the project-specific shortcut step
    When I log in with "${valid.username}" and "${valid.password}"
    Then I should be on "HomePage" page
