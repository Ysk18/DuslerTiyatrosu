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

    /** "Log a film": the app's button at the top of the diary; on the web the button in the header of one's own cinema. */
    public static final Locator LOG = Locator.testId("M-DIARY-04.log").web(Locator.testId("W-PROFILE-05.log-film"));

    // ---- The diary film's entry (diary.film.title = Arrival) ----

    /** In the app inside {@link #ENTRY_MORE}: a tap on the entry itself opens it to read (M-DIARY-03). */
    public static final Locator EDIT_ENTRY = Locator.accessibilityId("Edit entry: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Edit entry: Arrival']"));

    /**
     * App only: the entry's ⋮ ("More actions: Arrival"), which holds Edit entry, Write / Edit
     * review and Delete entry (UI-071); the web shows those actions on the row. Every entry has it, so
     * it also shows that the diary has the film.
     */
    public static final Locator ENTRY_MORE = Locator.accessibilityId("More actions: Arrival");

    /** In the app inside {@link #ENTRY_MORE}. */
    public static final Locator DELETE_ENTRY = Locator.accessibilityId("Delete entry: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Delete entry: Arrival']"));

    /** Shown while the entry has no review (in the app inside {@link #ENTRY_MORE}). */
    public static final Locator WRITE_REVIEW = Locator.accessibilityId("Write review: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Write review: Arrival']"));

    /** Shown once the entry has a review (in the app inside {@link #ENTRY_MORE}). */
    public static final Locator EDIT_REVIEW = Locator.accessibilityId("Edit review: Arrival")
            .web(Locator.css("#panel-diary button[aria-label='Edit review: Arrival']"));

    // ---- What an entry shows ----

    /** An entry rated 4 stars ("4 stars" is the rating's label in both apps). */
    public static final Locator FOUR_STARS =
            Locator.accessibilityId("4 stars").web(Locator.css("#panel-diary [aria-label='4 stars']"));

    public static final Locator THREE_AND_A_HALF_STARS =
            Locator.accessibilityId("3.5 stars").web(Locator.css("#panel-diary [aria-label='3.5 stars']"));

    /** The "Rewatch" mark of an entry ({@code M-DIARY-04.entry-<id>.rewatch}, {@code W-DIARY-03.entry-<id>.rewatch}). */
    public static final Locator REWATCH_MARK = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04\\.entry-.+\\.rewatch\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.entry-' AND name ENDSWITH '.rewatch'"))
            .web(Locator.css("#panel-diary [data-testid^='W-DIARY-03.entry-'][data-testid$='.rewatch']"));

    /** "Show spoiler" of a spoiler review, which stays hidden until it is chosen (FR-08.3). */
    public static final Locator SHOW_SPOILER = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04.entry-.+.show-spoiler\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.entry-' AND name ENDSWITH '.show-spoiler'"))
            .web(Locator.css("#panel-diary [data-testid$='.show-spoiler']"));

    /**
     * The SPOILER label on the author's own spoiler review, which the author reads open in their
     * diary (W-DIARY-03.entry-in-a-side-panel); visitors get "Show spoiler" instead.
     */
    public static final Locator SPOILER_LABEL = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04\\.entry-.+\\.spoiler\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.entry-' AND name ENDSWITH '.spoiler'"))
            .web(Locator.css("#panel-diary [data-testid^='W-DIARY-03.entry-'][data-testid$='.spoiler-label']"));

    /**
     * The text of an entry's review, once shown ({@code M-DIARY-04.entry-<id>.text},
     * {@code W-DIARY-03.entry-<id>.text}); a spoiler review has none until "Show spoiler".
     */
    public static final Locator REVIEW_TEXT = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04\\.entry-.+\\.text\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.entry-' AND name ENDSWITH '.text'"))
            .web(Locator.css("#panel-diary [data-testid^='W-DIARY-03.entry-'][data-testid$='.text']"));

    // ---- "Delete this entry?" ----

    public static final Locator CONFIRM_DELETE = Locator.testId("M-DIARY-04.delete-dialog.confirm")
            .web(Locator.testId("W-DIARY-03.delete-dialog.confirm"));

    public static final Locator CANCEL_DELETE = Locator.testId("M-DIARY-04.delete-dialog.cancel")
            .web(Locator.testId("W-DIARY-03.delete-dialog.cancel"));

    // ---- Month filter (app only: the web diary has no year or month filter yet, FR-08.5) ----

    /** The month filter: the app shows the months as chips above the list, "All" first. */
    public static final Locator MONTH = Locator.testId("M-DIARY-04.month-all");

    /** "All" in the month chips. */
    public static final Locator ALL_MONTHS = Locator.testId("M-DIARY-04.month-all");

    /**
     * The current month in the month chips: its id is {@code M-DIARY-04.month-<yyyy>-<mm>} and the
     * chips list the newest month first, so the first match is this month.
     */
    public static final Locator THIS_MONTH = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-04.month-[0-9]{4}-[0-9]{2}\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-04.month-2'"));
}
