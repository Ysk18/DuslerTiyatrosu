package com.automation.projects.solaris.hooks;

import io.cucumber.java.Before;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;

/**
 * Gives the Movie Night and Film Event scenarios dates relative to the run, so they never run out
 * (#212 review): the start is 30 days ahead and the voting deadline 29 days ahead, both at 8 PM.
 * They are the keys an en-US Chrome date-time field takes (month, day, year, hour, minute, AM/PM),
 * read by {@code ${screenings.startsAt}} and {@code ${screenings.deadline}}. A value given with
 * {@code -Dscreenings.startsAt=…} wins.
 */
public class ScreeningDatesHook {

    private static final DateTimeFormatter DAY = DateTimeFormatter.ofPattern("MMddyyyy");

    @Before(order = -5)
    public void setScreeningDates() {
        LocalDate today = LocalDate.now();
        setIfMissing("screenings.startsAt", today.plusDays(30));
        setIfMissing("screenings.deadline", today.plusDays(29));
    }

    private static void setIfMissing(String key, LocalDate day) {
        if (System.getProperty(key) == null) {
            System.setProperty(key, DAY.format(day) + "0800PM");
        }
    }
}
