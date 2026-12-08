@web
Feature: Movie Night
  Room members plan an online Movie Night: the creator sets the title, the start and the voting
  deadline, the group gets film suggestions, members join and vote yes or no on each candidate,
  and after the deadline the night shows the winner with a countdown and where to watch it
  (FR-13.1–FR-13.9; W-NIGHT-02 to 05 on the web, M-NIGHT-02 to 05 in the app).
  They run in the seeded room ${screenings.roomId} (db/seed/090_chat_demo_rooms.sql: demo04 owns
  it, demo05 is a member) and its decided night ${screenings.decidedNightId}
  (095_screenings_demo_nights.sql), so run `yarn db:reset` first. The web date fields take the
  keys of an en-US Chrome (screenings.startsAt in testdata.properties).

  @FR-13.1 @FR-13.2 @FR-13.5
  Scenario: A room member creates a Movie Night and votes on a candidate
    Given I open "/login?next=/rooms/${screenings.roomId}/plans"
    Then I should be on "LogInPage" page
    When I send "${screenings.creatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomPlansPage" page
    When I tap on "NEW_MOVIE_NIGHT"
    Then I should be on "CreateMovieNightPage" page
    When I send "${screenings.nightTitle}" to "TITLE"
    And I send "${screenings.startsAt}" to "STARTS"
    And I send "${screenings.deadline}" to "DEADLINE"
    And I tap on "CREATE"
    Then I should be on "MovieNightPage" page
    And I verify page for following items
      | FIRST_CANDIDATE |
      | FIRST_YES       |
      | FIRST_NO        |
    When I tap on "FIRST_YES"
    Then I verify page for following items
      | LEAVE |

  @FR-13.3
  Scenario: Another member joins the night
    Given I open "/login?next=/rooms/${screenings.roomId}/plans"
    Then I should be on "LogInPage" page
    When I send "${screenings.memberEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomPlansPage" page
    When I tap on "FIRST_NIGHT"
    Then I should be on "MovieNightPage" page
    When I tap on "JOIN"
    Then I verify page for following items
      | LEAVE     |
      | FIRST_YES |

  @FR-13.8 @FR-13.9
  Scenario: A decided night shows the countdown and where to watch the winner
    Given I open "/login?next=/movie-nights/${screenings.decidedNightId}"
    Then I should be on "LogInPage" page
    When I send "${screenings.memberEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "NightResultPage" page
    And I verify page for following items
      | COUNTDOWN      |
      | WHERE_TO_WATCH |
