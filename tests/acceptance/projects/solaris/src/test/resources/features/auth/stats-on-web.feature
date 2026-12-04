Feature: Statistics on the web from the app
  The yearly statistics exist only in the web app. The app opens them already logged in: it gets a
  single-use code valid for 60 seconds and opens /stats#code=… in the browser, where the web app
  exchanges it for a session (FR-01.20, identity spec section 8.6). A scenario drives one platform,
  so the path through the browser is not followed here: the app scenario checks that the action is
  there, the web scenario that a used or expired code asks to log in first and then opens the
  user's statistics. Uses the seeded demo account (yarn db:reset); nothing here changes it.

  # OpenStatsOnWebButton (apps/mobile/lib/features/account/web_handoff.dart) exists, but no screen
  # shows it yet; its widget test gives it the id M-PROFILE-02.stats-on-web (My cinema). Needs that
  # button on M-PROFILE-02 and MyCinemaPage.STATS_ON_WEB.
  @android @ios @pending @FR-01.20
  Scenario: My cinema offers the statistics on the web
    Given I should be on "WelcomePage" page
    When I tap on "LOG_IN"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "HomePage" page
    When I tap on "PROFILE_TAB"
    Then I should be on "MyCinemaPage" page
    And I verify page for following items
      | STATS_ON_WEB |

  # Needs #171 (YearStatsPage). The hand-off page and the Stats tab are on develop.
  @web @pending @FR-01.20
  Scenario: A code that is used or expired asks to log in first, then opens the statistics
    Given I open "/stats#code=acceptance-expired-code"
    Then I should be on "LogInPage" page
    When I send "${login.email}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "YearStatsPage" page
