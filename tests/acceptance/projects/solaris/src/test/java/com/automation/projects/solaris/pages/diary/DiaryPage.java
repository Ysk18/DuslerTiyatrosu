package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The owner's diary, newest first (FR-08.3, FR-08.4, FR-08.5): the app's diary screen (mobile
 * M-DIARY-04, `/diary`) and the Diary tab of the web cinema (W-DIARY-03 inside W-PROFILE-05,
 * `/u/<username>?tab=diary`).
 *
 * <p>Each entry's actions are named "Edit entry: &lt;title&gt;", "Delete entry: &lt;title&gt;" and "Write
 * review: …" / "Edit review: …" in both apps (web {@code aria-label}, app semantics label), so the
 * entry constants below are for the film the diary scenarios log, {@code diary.film.title} =
 * Arrival. The app's test ids of an entry carry its server id ({@code M-DIARY-04.entry-<id>.edit}),
 * which a scenario cannot know. With several entries of the film, the first match is the newest.
 */
public class DiaryPage {

    /** Web: the Diary tab's panel ({@code id="panel-diary"}). */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-04").web(Locator.css("#panel-diary"));

    /** Web: the tab itself, to open the diary from another tab of the cinema. */
    public static final Locator DIARY_TAB = Locator.css("#tab-diary");

    /**
     * "Log a film": the app's floating button; on the web the button in the header of one's own cinema.
     * TODO(locator): web has no test id on it (proposed {@code W-PROFILE-05.log-film}).
     */
    public static final Locator LOG = Locator.testId("M-DIARY-04.log")
            .web(Locator.xpath("//*[@data-testid='W-PROFILE-05']//header//button[normalize-space()='Log a film']"));

    // ---- The diary film's entry (diary.film.title = Arrival) ----

    public static final Locator EDIT_ENTRY = Locator.accessibilityId("Edit entry: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Edit entry: Arrival']"));

    public static final Locator DELETE_ENTRY = Locator.accessibilityId("Delete entry: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Delete entry: Arrival']"));

    /** Shown while the entry has no review. */
    public static final Locator WRITE_REVIEW = Locator.accessibilityId("Write review: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Write review: Arrival']"));

    /** Shown once the entry has a review. */
    public static final Locator EDIT_REVIEW = Locator.accessibilityId("Edit review: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Edit review: Arrival']"));

    // ---- What an entry shows ----

    /** An entry rated 4 stars ("4 stars" is the rating's label in both apps). */
    public static final Locator FOUR_STARS =
            Locator.accessibilityId("4 stars").web(Locator.css("#panel-diary [aria-label='4 stars']"));

    public static final Locator THREE_AND_A_HALF_STARS =
            Locator.accessibilityId("3.5 stars").web(Locator.css("#panel-diary [aria-label='3.5 stars']"));

    /**
     * The "Rewatch" mark of an entry. TODO(locator): no test id in either app (proposed
     * {@code M-DIARY-04.entry-<id>.rewatch} / a {@code data-testid} on the web badge).
     */
    public static final Locator REWATCH_MARK = Locator.xpath(
                    "//*[@text='Rewatch' or @content-desc='Rewatch']")
            .ios(Locator.iosPredicate("label == 'Rewatch'"))
            .web(Locator.xpath("//*[@id='panel-diary']//span[normalize-space()='Rewatch']"));

    /** "Show spoiler" of a spoiler review, which stays hidden until it is chosen (FR-08.3). */
    public static final Locator SHOW_SPOILER = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04.entry-.+.show-spoiler\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.entry-' AND name ENDSWITH '.show-spoiler'"))
            .web(Locator.xpath("//*[@id='panel-diary']//button[normalize-space()='Show spoiler']"));

    /**
     * The text of the diary scenarios' review: every review in {@code testdata.properties}
     * ({@code diary.review*}) starts with "Acceptance check". TODO(locator): the review text has no
     * test id in either app.
     */
    public static final Locator REVIEW_TEXT = Locator.xpath(
                    "//*[contains(@text,'Acceptance check') or contains(@content-desc,'Acceptance check')]")
            .ios(Locator.iosPredicate("label CONTAINS 'Acceptance check'"))
            .web(Locator.xpath("//*[@id='panel-diary']//p[contains(.,'Acceptance check')]"));

    // ---- "Delete this entry?" ----

    public static final Locator CONFIRM_DELETE = Locator.testId("M-DIARY-04.delete-dialog.confirm")
            .web(Locator.xpath("//div[@role='dialog'][.//h2[normalize-space()='Delete this entry?']]"
                    + "//button[normalize-space()='Delete']"));

    public static final Locator CANCEL_DELETE = Locator.testId("M-DIARY-04.delete-dialog.cancel")
            .web(Locator.xpath("//div[@role='dialog'][.//h2[normalize-space()='Delete this entry?']]"
                    + "//button[normalize-space()='Cancel']"));

    // ---- Month filter (app only: the web diary has no year or month filter yet, FR-08.5) ----

    /** The month button above the list ("All entries" or the chosen month). */
    public static final Locator MONTH = Locator.testId("M-DIARY-04.month");

    /** "All entries" in the month sheet. */
    public static final Locator ALL_MONTHS = Locator.testId("M-DIARY-04.month-all");

    /**
     * The current month in the month sheet: its id is {@code M-DIARY-04.month-<yyyy>-<mm>} and the
     * sheet lists the newest month first, so the first match is this month.
     */
    public static final Locator THIS_MONTH = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04.month-[0-9]{4}-[0-9]{2}\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.month-2'"));
}
