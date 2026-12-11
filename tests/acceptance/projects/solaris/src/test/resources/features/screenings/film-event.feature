@web
Feature: Film Event
  Room members plan an in-person screening: the creator picks the film, the time, the venue and a
  ticket link; members say they are going and mark that they have a ticket, and Home then shows
  the event's ticket card (FR-14.1–FR-14.4; W-EVENT-01 to 03 on the web, M-EVENT-01 and 02 in
  the app). Solaris never sells tickets: the link opens the ticket site.
  They run in the seeded room of features/screenings/movie-night.feature and its Film Event
  ${screenings.eventId} (db/seed/095_screenings_demo_nights.sql), so run `yarn db:reset` first.
  Each scenario stands on its own, and the going scenario says Not going at the end, so it can run
  twice.

  @FR-14.1
  Scenario: A room member creates a Film Event with a ticket link
    Given I open "/login?next=/rooms/${screenings.roomId}/plans"
    Then I should be on "LogInPage" page
    When I send "${screenings.creatorEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "RoomPlansPage" page
    When I tap on "NEW_FILM_EVENT"
    Then I should be on "CreateFilmEventPage" page
    When I send "${diary.film.title}" to "FILM_QUERY"
    And I tap on "FILM_SEARCH"
    And I tap on "FIRST_FILM"
    And I send "${screenings.startsAt}" to "STARTS"
    And I send "${screenings.venueName}" to "VENUE_NAME"
    And I send "${screenings.venueAddress}" to "VENUE_ADDRESS"
    And I send "${screenings.ticketUrl}" to "TICKET_URL"
    And I tap on "CREATE"
    Then I should be on "FilmEventPage" page
    And I verify page for following items
      | TICKET_LINK |

  @FR-14.2 @FR-14.3 @FR-14.4
  Scenario: A member goes, marks a ticket and gets the ticket card on Home
    Given I open "/login?next=/film-events/${screenings.eventId}"
    Then I should be on "LogInPage" page
    When I send "${screenings.memberEmail}" to "EMAIL"
    And I send "${login.password}" to "PASSWORD"
    And I tap on "LOG_IN"
    Then I should be on "FilmEventPage" page
    When I tap on "GOING"
    Then I verify page for following items
      | TICKET    |
      | NOT_GOING |
    When I tap on "TICKET"
    And I open "/"
    Then I should be on "HomePage" page
    And I verify page for following items
      | TicketCards.TICKET_CARD |
    When I open "/film-events/${screenings.eventId}"
    Then I should be on "FilmEventPage" page
    When I tap on "NOT_GOING"
    Then I verify page for following items
      | GOING |
