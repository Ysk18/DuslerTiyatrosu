package com.automation.projects.solaris.hooks;

import com.automation.core.config.FrameworkConfig;
import io.cucumber.java.Before;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;

/**
 * Gives the Movie Night and Film Event scenarios dates relative to the run, so they never run out
 * (#212 review): the start is 30 days ahead and the voting deadline 29 days ahead, both at 8 PM.
 * They are the keys an en-US Chrome date-time field takes (month, day, year, hour, minute, AM/PM),
 * read by {@code ${screenings.startsAt}} and {@code ${screenings.deadline}}. A value given with
 * {@code -Dscreenings.startsAt=…} or the environment ({@code SCREENINGS_STARTSAT}) wins, in the
 * framework's usual order. Only the scenarios that create a night or an event type the dates, so
 * the hook runs only for them.
 */
public class ScreeningDatesHook {

    private static final DateTimeFormatter DAY = DateTimeFormatter.ofPattern("MMddyyyy");

    @Before(value = "@FR-13.1 or @FR-14.1", order = -5)
    public void setScreeningDates() {
        LocalDate today = LocalDate.now();
        setIfMissing("screenings.startsAt", today.plusDays(30));
        setIfMissing("screenings.deadline", today.plusDays(29));
    }

    private static void setIfMissing(String key, LocalDate day) {
        // A system property set here would hide an environment value from TestData (#212 review),
        // and TestData treats a blank value as not set (#231 review), so this does too.
        if (isBlank(System.getProperty(key)) && isBlank(System.getenv(FrameworkConfig.envName(key)))) {
            System.setProperty(key, DAY.format(day) + "0800PM");
        }
    }

    private static boolean isBlank(String value) {
        return value == null || value.isBlank();
    }
}
