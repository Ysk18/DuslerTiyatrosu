package com.automation.projects.solaris.hooks;

import com.automation.core.config.FrameworkConfig;
import io.cucumber.java.Before;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

/**
 * Gives the Movie Night and Film Event scenarios dates relative to the run, so they never run out
 * (#212 review): the start is 30 days ahead and the voting deadline 29 days ahead, both at 20:00.
 * They are typed into the web's date field (C-DATE-TIME-FIELD), which reads a day with its time
 * after it ("15 Jan 2027 20:00") and sets both, read by {@code ${screenings.startsAt}} and {@code ${screenings.deadline}}. A value given with
 * {@code -Dscreenings.startsAt=…} or the environment ({@code SCREENINGS_STARTSAT}) wins, in the
 * framework's usual order. Only the scenarios that create a night or an event type the dates, so
 * the hook runs only for them.
 */
public class ScreeningDatesHook {

    private static final DateTimeFormatter DAY = DateTimeFormatter.ofPattern("d MMM yyyy", Locale.ENGLISH);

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
            System.setProperty(key, DAY.format(day) + " 20:00");
        }
    }

    private static boolean isBlank(String value) {
        return value == null || value.isBlank();
    }
}
