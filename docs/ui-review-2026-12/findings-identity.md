# UI/UX review 2026-12: identity findings (38)

Back to the [summary](README.md).

<a id="ui-003"></a>

## UI-003 · critical · Mobile: block and report are built but unreachable from a cinema, a review or a list (main flows 'Block from a cinema', 'Report a review' blocked)

- **Area:** identity · **Owner:** `eemreyazc` (with cigdemahmet27) · **Platform:** mobile · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-01, M-FILM-01, M-LISTS-04, M-SAFETY-01, M-SAFETY-02, M-SAFETY-03
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-02, mobile-identity-profile-03; code code-identity-02

### Observed

report_sheet.dart defines ReportTarget.user, .review and .list, and SafetyMenuButton wraps them. The only callers are chat (room_screen.dart:892), Movie Night and Film Event. CinemaScreen's AppBar passes only `widget.actions`, which is the bell on the own Profile tab. _ReviewItem in film_reviews.dart has no menu, and ListScreen's AppBar is a bare `AppBar(title: Text('List'))`. The main flows 'Block from a cinema' and 'Report a review' are impossible on mobile, while the Blocked users empty state tells users to 'block them from their cinema'.

Seen by walkers:

- mobile-identity-profile-02 (mobile; phone 390x844): Visited cinema has no ⋯ menu, so a user cannot be blocked, reported or shared from their cinema
- mobile-identity-profile-03 (mobile; phone 390x844): Reviews on the film page and other users' lists cannot be reported (main flow 'Report a review' is blocked)

Native check (Android 15 emulator): reproduced. demo12's cinema (opened from the review author on Moonlight) has only Back in the app bar; long-pressing demo12's review does nothing. Report and Block exist only in chat and in the night/event ⋯.

### Expected

M-PROFILE-01.denizs-cinema-menu: ⋯ with Share cinema / Report `user` / Block `user`. M-FILM-01 .review-menu and M-LISTS-04 .list-menu-report → M-SAFETY-02 / M-SAFETY-01 (screen-map main flows).

### Steps

- mobile-identity-profile-02: Log in as demo11 → open the Moonlight film page → tap the review author demo12 (or open /#/u/ada) → look for a menu.
- mobile-identity-profile-03: Log in as demo11 → /#/film/376867 → scroll to Reviews → look for a menu on demo12's review. Open demo12's cinema → Lists → open the list.

### Evidence

![UI-003 evidence 1: p-125-visited-demo12.png](img/UI-003-1.webp)

![UI-003 evidence 2: m-M-PROFILE-01.denizs-cinema-menu-0.png](img/UI-003-2.webp)

![UI-003 evidence 3: p-114-visited-ada.png](img/UI-003-3.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The safety sheets were never wired into the profile, diary and list screens.

- `apps/mobile/lib/features/profile/cinema_screen.dart:129`
- `apps/mobile/lib/features/diary/film_reviews.dart:298`
- `apps/mobile/lib/features/profile/list_screen.dart:220`
- `apps/mobile/lib/features/safety/report_sheet.dart:39`
- `apps/mobile/lib/features/safety/safety_menu.dart:32`

### Fix

In CinemaScreen, when the cinema is not the viewer's own, add `SafetyMenuButton(id: 'M-PROFILE-01.menu', target: ReportTarget.user(id:, username:), items: [share], onBlocked: () => context.pop())`. Add a ⋯ SafetyMenuButton with ReportTarget.review(id:, author:) to every _ReviewItem not written by the viewer, and ReportTarget.list to a visited ListScreen's app bar. Add widget tests that the menu is absent on one's own content. Owners: profile/diary (`cigdemahmet27`) with identity.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-014"></a>

## UI-014 · high · Suspended screen shows no reason, end date or support contact (the API never sends them), though staff dialogs promise the reason

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-09, M-AUTH-08, W-ADMIN-05
- **Viewports:** desktop 1440, phone 390, phone 390x844, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-identity-05, mobile-identity-profile-18, gap-scen-05; code code-identity-05

### Observed

AppError::AccountSuspended has no payload, so every 403 is just {code: account_suspended}. The web page shows a fixed sentence and Log out. Mobile always says "Until it's lifted.", which is false for a 7-day suspension, and omits "While your account is suspended, you can't use Solaris.". Neither shows a support contact. Meanwhile admin/SuspendDialog.tsx:26/184 and moderation/SuspendDialog.tsx:72/182 tell staff 'they see the suspended screen with your reason'.

Pass 2 (gap-scen-05) reproduced it with a real 1-day suspension (gsc_emir, until Wed 16 Dec): the app's suspended screen says 'Until it's lifted.' (suspended_screen.dart:50), and the web W-AUTH-09 shows no end at all.

Seen by walkers:

- web-identity-05 (web; desktop 1440, phone 390): Suspended screen gives no reason, no end date and no way to contact anyone
- mobile-identity-profile-18 (mobile; phone 390x844): Suspended screen gives no explanation and no way to contact support or appeal
- gap-scen-05 (pass 2; mobile; phone 390 (app)): The app's suspended screen says 'Until it's lifted.' for a 1-day suspension

Native check (Android 15 emulator): reproduced. gizem@solaris.test: 'ACCOUNT SUSPENDED / Your account is suspended / Until it's lifted.' and Log out only; no reason, end date or support contact.

### Expected

copy.md AUTH: '**Your account is suspended** · Until {date} / Until it's lifted. · Reason: {reason} · Log out'. W-AUTH-09 / M-AUTH-08.suspended-with-reason: the 'REASON FROM THE SOLARIS TEAM' card and 'Think this is a mistake? Write to support@…' (FR-02.10).

### Steps

- web-identity-05: Log in as gizem@solaris.test at 1440 or 390.
- mobile-identity-profile-18: Log in as gizem@solaris.test.
- gap-scen-05: admin suspends gsc_emir for 1 day while gsc_emir is logged in to the app; gsc_emir taps Film twins.

### Evidence

![UI-014 evidence 1: suspended-desktop.png](img/UI-014-1.webp)

![UI-014 evidence 2: p-136-suspended.png](img/UI-014-2.webp)

![UI-014 evidence 3: f-W-AUTH-09.png](img/UI-014-3.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

crates/kernel/src/error.rs:28 carries no details. The kernel is closed (ADR 0016), so nothing was added. Both clients then hard-code a no-reason screen.

- `crates/kernel/src/error.rs:28`
- `crates/identity/src/service/resolver.rs:42`
- `apps/web/src/features/identity/SuspendedPage.tsx:9`
- `apps/mobile/lib/features/auth/suspended_screen.dart:49`
- `apps/web/src/features/admin/SuspendDialog.tsx:26`
- `apps/web/src/features/moderation/SuspendDialog.tsx:182`

- `apps/mobile/lib/features/auth/suspended_screen.dart:50`

### Fix

Without touching the kernel: add an identity route such as `POST /api/auth/suspension` (web: authorised by the refresh cookie; mobile: by the refresh token in the body) that returns {until, reason} only for the suspended owner of that refresh token (rate-limited, with an HTTP test). Render it on SuspendedPage and SuspendedScreen with copy.md texts and a support mailto. Until that lands, mobile should show the generic sentence and not claim 'Until it's lifted', and the staff dialogs should not promise the reason.

---

<a id="ui-015"></a>

## UI-015 · high · 'Preview my cinema as' is a placeholder on mobile and missing on web: users cannot check what their privacy levels expose

- **Area:** identity · **Owner:** `eemreyazc` (with cigdemahmet27) · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** M-PRIVACY-02, W-PRIVACY-01
- **Viewports:** phone 390x844, desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-07, web-identity-12; code code-identity-07

### Observed

Mobile PrivacyPreviewScreen draws initials, `username` and grey boxes named Reviews/Lists/Watchlist/Statistics. Its own doc says 'The sections are named only: the cinema itself (M-PROFILE-02) … takes over this body when it lands', and that never happened. The web PrivacyPage has no preview section at all.

Seen by walkers:

- mobile-identity-profile-07 (mobile; phone 390x844): 'Preview my cinema as' shows a placeholder skeleton, not the cinema a visitor would see
- web-identity-12 (web; desktop 1440): Privacy has no 'Preview my cinema as' section

Native check (Android 15 emulator): reproduced. Preview as Visitor shows the avatar, `demo24` and five plain boxes (Diary/Reviews/Lists/Watchlist/Statistics) with 'Visitors see everything.'; no real cinema preview.

### Expected

M-PRIVACY-02.preview-as-visitor/.preview-as-match and W-PRIVACY-01 'PREVIEW MY CINEMA AS': the real cinema rendered with that audience's visibility (FR-02.4, FR-02.11).

### Steps

- mobile-identity-profile-07: demo11 → Settings → Privacy → set Diary Private → Preview as Visitor, then Match.
- web-identity-12: Log in as demo01 and open /settings/privacy at 1440.

### Evidence

![UI-015 evidence 1: privacy-desktop.png](img/UI-015-1.webp)

![UI-015 evidence 2: p-109-preview-visitor.png](img/UI-015-2.webp)

![UI-015 evidence 3: m-M-PRIVACY-02.preview-as-visitor-15.png](img/UI-015-3.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

privacy_preview_screen.dart:23-26 is an interim stub. The web section was never built (identity spec §26 'not built').

- `apps/mobile/lib/features/privacy/privacy_preview_screen.dart:23`
- `apps/web/src/features/identity/PrivacyPage.tsx:41`

### Fix

Reuse the cinema screens with a `viewerOverride` (or add a `GET /api/users/me/cinema?as=visitor|match` in profile that applies the visibility rules to the owner's data). On mobile, render CinemaScreen read-only. On web, add the preview rows linking to /u/<me>?preview=visitor.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-016"></a>

## UI-016 · high · Staging: Google sign-in is refused (origin not authorised, CSP blocks GSI styles), leaving a blank band and unstyled Turkish text on Log in

- **Area:** identity · **Owner:** `eemreyazc` (with akifdundar) · **Platform:** web · **Kind:** error · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-02, W-AUTH-04, W-ACCOUNT-01, W-AUTH-03
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-04; code code-identity-08

### Observed

GoogleButton only reports `onUnavailable` when the GSI _script_ fails to load. A 403 inside Google's button iframe is not seen, so GoogleSection keeps the slot and the 'or with e-mail' separator. CSP style-src allows only 'self' and https://accounts.google.com/gsi/style, so GSI's injected inline styles are blocked and the fallback renders unstyled.

Seen by walkers:

- web-identity-04 (web; desktop 1440): Staging: Google sign-in is broken and leaves a large empty gap with raw Turkish text on Log in

### Expected

W-AUTH-02: a working 'Sign in with Google' pill. If Google cannot load, the section collapses (GoogleButton's own contract).

### Steps

- web-identity-04: Open the staging /login anonymously at 1440x900 and wait 4 s.

### Evidence

![UI-016 evidence 1: staging-login-desktop.png](img/UI-016-1.webp)

### Cause

Deployment configuration: the staging origin is missing from the OAuth client's Authorized JavaScript origins, and the CSP style-src is too strict for GSI. The code relies on script load failure only.

- `infra/caddy/Caddyfile:24`
- `apps/web/src/features/identity/GoogleButton.tsx:41`
- `apps/web/src/features/identity/GoogleSignIn.tsx:22`

### Fix

Add https://solaris-staging.swedencentral.cloudapp.azure.com to the OAuth client's JS origins. Follow Google's CSP guidance for GSI styles (style-src needs the gsi/style host; if inline styles remain, scope a nonce or accept 'unsafe-inline' for styles only), then run scripts/check-caddy-headers.sh. In GoogleButton, hide the slot when the button has not rendered an iframe of non-zero height within about 3 s (MutationObserver on parent), and reserve its 44 px height with a skeleton.

Co-owners to involve: akifdundar.

---

<a id="ui-057"></a>

## UI-057 · medium · 'Logged out in another tab' / 'You've been logged out' banners never appear (WebSocket 4001 signs out without a reason first)

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-02
- **Viewports:** laptop 1280
- **Sources:** walks web-identity-06; code code-identity-09

### Observed

When a session is revoked (logout in another tab, Log out everywhere, password change), the server closes the tab's /ws with 4001 before anything else arrives. live.ts handles 4001 with `signOutLocally()`, which sets {status:'anonymous'} with no `ended`. The BroadcastChannel 'logged-out' message then comes, but session.ts:153 ignores it because the session is already anonymous. RequireLogin redirects, and LoginPage (lines 135-144) finds no `ended`. The Bell keeps the socket open on every page, so this always wins.

Seen by walkers:

- web-identity-06 (web; laptop 1280): Logging out in another tab or on another device sends the user to Log in with no explanation

### Expected

W-AUTH-02.logged-out-in-another-tab and .session-ended-elsewhere banners (copy.md AUTH). The mobile client already does this: live_connection.dart:250-252 calls `_session.expire()`.

### Steps

- web-identity-06: Log in as demo02. Open a second tab on /settings/privacy. In the first tab use the account menu → Log out, then look at the second tab. For the other case: log in on two browser profiles, use Log out everywhere on one, then change a privacy level on the other.

### Evidence

![UI-057 evidence 1: session-logged-out-other-tab-2.png](img/UI-057-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/web/src/api/live.ts:163 calls signOutLocally() instead of ending with reason 'elsewhere'. The tab message is ignored once the session is anonymous.

- `apps/web/src/api/live.ts:163`
- `apps/web/src/api/session.ts:153`
- `apps/web/src/api/session.ts:108`
- `apps/web/src/features/identity/LoginPage.tsx:135`

### Fix

Add `export function expireSession() { if (session.status === 'authenticated') update({status:'anonymous', ended:'elsewhere'}, null); }` in session.ts and call it for 4001. In logOut(), post the 'logged-out' tab message _before_ the server call so sibling tabs get 'other-tab' first. Let the channel handler upgrade an anonymous session that has no `ended`. Add live.test.ts and session tests for both orders.

---

<a id="ui-058"></a>

## UI-058 · medium · Username availability and password strength known only after submit, one error per round trip; duplicated (web) and stale (app) hints

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-03, W-ACCOUNT-02, W-ACCOUNT-01, M-AUTH-02, M-ACCOUNT-02, W-AUTH-06
- **Viewports:** desktop 1440, phone 390, phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-identity-13, mobile-identity-profile-14, mobile-identity-profile-21; code code-identity-12

### Observed

The API has no availability or strength route. register() checks the password (zxcvbn) before the username, so 'ada' + 'password12' fails on the password first and on 'taken' only on the next submit. Web Field renders the error _and_ the help text ('Use at least 10 characters.' + 'At least 10 characters.'). Mobile create_account_screen updates errors only on blur or submit, so a fixed field keeps its old error. ChangeUsername (mobile) has Save enabled for the unchanged name, which spends a UsernameChangePerUser attempt, and pops back without a toast.

Seen by walkers:

- web-identity-13 (web; desktop 1440, phone 390): Sign-up and Change password lack the username check, strength meter and terms line, and show duplicated hints
- mobile-identity-profile-14 (mobile; phone 390x844, smallphone 360x740): Create account checks the username and password only on submit, one error per round trip, and leaves stale errors
- mobile-identity-profile-21 (mobile; phone 390x844): Change username saves without any confirmation and is checked only on submit

Native check (Android 15 emulator): reproduced. Empty submit gives all errors. With 'ada' + 'aaaaaaaaaa' only the password error comes first; after fixing it the next round gives 'That username is taken.' The hint 'Use at least 10 characters.' stays after typing 10.

### Expected

W-AUTH-03/.field-errors and M-AUTH-02: '✓ Available' 400 ms after typing stops, a 4-step strength meter, one message per field that clears when the field becomes valid. M-ACCOUNT-02 likewise, with a confirmation.

### Steps

- web-identity-13: Open /register. Type 'ada' as username and wait, then type 'aaaaaaaaaa' as password. Submit empty, then submit 'not-an-email' / 'AB' / 'short'.
- mobile-identity-profile-14: Welcome → Create account → Create account (empty) → type 'notanemail', 'ab' → change to 'ada' → enter password 'password12' → submit → fix password → submit.
- mobile-identity-profile-21: Account & security → Username → type 'ada' → Save → type a free name → Save.

### Evidence

![UI-058 evidence 1: reg-field-errors.png](img/UI-058-1.webp)

_16 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

crates/identity has no check endpoint, and service/accounts.rs:38-55 validates the password before the username. The client field components render both texts, and mobile clears errors only on blur.

- `crates/identity/src/service/accounts.rs:40`
- `apps/web/src/features/identity/parts.tsx:113`
- `apps/web/src/features/identity/RegisterPage.tsx:105`
- `apps/mobile/lib/features/auth/create_account_screen.dart:49`
- `apps/mobile/lib/features/account/change_username_screen.dart:51`

### Fix

Add `GET /api/users/username-available?name=` (usernames are public at /u/<name>, so no enumeration concern; rate-limit per IP) and check the username before the password in register so all field errors come back together. Return the zxcvbn score and feedback from a `POST /api/auth/password/strength` or score on the client with a zxcvbn port. Web parts.tsx: render `help` only when there is no error. Mobile: re-validate in onChanged once an error is shown; disable Save while the name equals me.username and show a SnackBar 'Saved.'. Note: 'AB' is lowercased on the web and rejected only for length (not a bug), but the field should lowercase as you type like mobile does.

---

<a id="ui-059"></a>

## UI-059 · medium · Verify/reset link pages render inside the app shell, lack 'Open the Solaris app', and a reused verify link only offers 'Send a new link'

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-07, W-AUTH-08
- **Viewports:** phone 390
- **Sources:** walks web-identity-14; code code-identity-13

### Observed

identityRoutes are children of the Layout route, so /verify-email and /reset-password get the full (phone-overflowing) header. VerifyEmailPage 'verified' offers only 'Log in on the web', although the text says 'Go back to the app'. ExpiredLink shows 'Send a new link', which asks for the e-mail, even for an already-verified account.

Seen by walkers:

- web-identity-14 (web; phone 390): Verify and reset link pages open inside the full app header and lack 'Open the Solaris app'; a reused verify link tells a verified user to get a new link

### Expected

W-AUTH-07.verify-email-verified (shell E2): standalone centred page, wordmark, check icon, 'Open the Solaris app' + 'Log in on the web'. A used link should offer Log in.

### Steps

- web-identity-14: Register (Mailpit at http://localhost:56526), open the verify link in a new tab at 390, then open it again.

### Evidence

![UI-059 evidence 1: verify-success-phone.png](img/UI-059-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

router.tsx puts every feature route under <Layout/>. VerifyEmailPage.tsx:44-54 and 78-134 have no app link and no Log in action.

- `apps/web/src/app/router.tsx:38`
- `apps/web/src/features/identity/routes.tsx:25`
- `apps/web/src/features/identity/VerifyEmailPage.tsx:44`
- `apps/web/src/features/identity/VerifyEmailPage.tsx:123`

### Fix

Add a second top-level route branch without Layout (still inside SuspendedGate) for verify-email, reset-password and the stats hand-off. Add an 'Open the Solaris app' deep link (solaris://login or the app link domain). Add 'Log in' next to 'Send a new link' in ExpiredLink.

---

<a id="ui-060"></a>

## UI-060 · medium · A used reset link shows the password form and says 'expired' only after the user types a new password

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-08
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-15; code code-identity-14

### Observed

ResetPasswordPage starts in 'form' whenever a token is present. The token is first sent with the new password, and EXPIRED_LINK then switches to a page titled 'This link has expired' with 'Reset links work for 30 minutes', even when the link was simply used.

Seen by walkers:

- web-identity-15 (web; desktop 1440): A used reset link still shows the 'Set a new password' form, and the expiry message only comes after the user types a password

### Expected

W-AUTH-08.reset-password-expired as soon as an unusable link opens, or at least 'This link has expired or was already used' (the verify page's wording).

### Steps

- web-identity-15: Forgot password for an own account, use the link once, then open the same link again.

### Evidence

![UI-060 evidence 1: reset-reused.png](img/UI-060-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No token check exists (crates/identity/src/http/auth.rs:363 is the only reset route). The expired copy ignores the 'used' case.

- `apps/web/src/features/identity/ResetPasswordPage.tsx:19`
- `apps/web/src/features/identity/ResetPasswordPage.tsx:91`
- `crates/identity/src/http/auth.rs:363`

### Fix

Add `POST /api/auth/password/reset/check {token}` → 204/422 (no side effects, rate-limited) and call it on mount. Change the heading and text to 'expired or was already used'.

---

<a id="ui-061"></a>

## UI-061 · medium · Submit buttons use `disabled` while sending, so focus drops to <body> (outside the dialog) and errors are not focused

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** W-ACCOUNT-01, W-ACCOUNT-02, W-SAFETY-01, W-SAFETY-02, W-SAFETY-03, W-AUTH-02, W-AUTH-03, W-AUTH-05, W-AUTH-06, W-AUTH-08
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-16; code code-identity-15

### Observed

Clicking a submit button focuses it. Then `disabled={busy}` removes it from focus and document.activeElement becomes <body>, outside the modal's focus trap. On error nothing moves focus to the invalid field (Register does with focusFirstInvalid, the dialogs do not).

Seen by walkers:

- web-identity-16 (web; desktop 1440): Keyboard focus drops to <body> after a failed submit in Change password and Delete account

### Expected

Focus stays in the dialog and moves to the field with the error (D3 note 'focus is trapped'; identity spec §26).

### Steps

- web-identity-16: demo01 → /settings/account → Change password → current 'not-my-password-1', new 'Brand-New-Projector-77' → click Change password. Check document.activeElement. Repeat with Delete account and a wrong password, then Cancel.

### Evidence

![UI-061 evidence 1: acct-password-wrong-current-desktop.png](img/UI-061-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The `disabled={busy…}` pattern on submit buttons throughout identity.

- `apps/web/src/features/identity/AccountDialogs.tsx:91`
- `apps/web/src/features/identity/AccountDialogs.tsx:178`
- `apps/web/src/features/identity/AccountDialogs.tsx:334`
- `apps/web/src/features/identity/BlockDialog.tsx:67`
- `apps/web/src/features/identity/ReportDialog.tsx:222`
- `apps/web/src/features/identity/BlockedUsersPage.tsx:202`
- `apps/web/src/features/identity/LoginPage.tsx:179`

### Fix

Use `aria-disabled` and ignore clicks while busy (the styles already support aria-disabled). On a field error, focus the input (reuse focusFirstInvalid from RegisterPage). Add a Vitest check that activeElement stays inside the dialog after a 401.

---

<a id="ui-062"></a>

## UI-062 · medium · Region select saves on every change and disables itself: one arrow key sends a PATCH and drops keyboard focus

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** a11y · **Verdict:** PLAUSIBLE
- **Screens:** W-SETTINGS-01
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-16

### Observed

onChange calls save() at once and sets `disabled={saving}` on the <select>. In Chrome and Edge, arrow keys on a closed select fire change per step: the first ArrowDown sends PATCH /api/users/me/country, disables the select (focus drops to <body>) and shows 'Saved.'. Reaching 'United States' from Turkey means several saves and losing focus each time.

### Expected

A keyboard user can move through the options and commit one choice. Focus stays on the control.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

- (walker/reviewer note) code reading; behaviour of <select> change events on arrow keys in Chromium

### Cause

apps/web/src/features/identity/RegionPage.tsx:71-75.

- `apps/web/src/features/identity/RegionPage.tsx:71`

### Fix

Do not disable the control while saving (use aria-busy and ignore overlapping saves, or debounce about 600 ms and send the last value). Better, build the designed combobox with an explicit selection (see code-identity-27).

---

<a id="ui-063"></a>

## UI-063 · medium · On phones Settings sections are a clipped sideways strip (Region off-screen), with no list → detail and no Log out

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-SAFETY-01, W-ACCOUNT-01, W-PRIVACY-01, W-SETTINGS-01
- **Viewports:** phone 390, smallphone 360
- **Sources:** walks web-identity-11; code code-identity-17

### Observed

SettingsLayout's `<ul className="flex gap-1 overflow-x-auto md:flex-col">` gives five whitespace-nowrap links in one scrolling row with no affordance, so Verified account and Region sit off-screen. The 'SETTINGS' label is a <p>, so each page has only its section h1. There is no Log out or About entry.

Seen by walkers:

- web-identity-11 (web; phone 390, smallphone 360): On phones, Settings sections sit in a clipped sideways tab strip ('Veri…', Region hidden)

### Expected

W-SAFETY-01.settings-phone-list (D14): a list (Account, Privacy, Blocked users, Verified account, Region, About, Log out) opening each section with a back arrow.

### Steps

- web-identity-11: Log in as demo01 at 390x844 and open /settings/account.

### Evidence

![UI-063 evidence 1: account-phone.png](img/UI-063-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/web/src/features/identity/SettingsLayout.tsx:11-36 defers the phone pattern ('a later refinement').

- `apps/web/src/features/identity/SettingsLayout.tsx:20`
- `apps/web/src/features/identity/routes.tsx:50`

### Fix

Below md, render /settings (index) as the list and each section with a back link to /settings. Keep the sidebar from md. Add Log out (with the design's confirmation) and About rows.

---

<a id="ui-064"></a>

## UI-064 · medium · App privacy controls truncate 'Matches only' to 'Matche...' on every row on phones

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-PRIVACY-01
- **Viewports:** phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-08; code code-identity-19

### Observed

Each segment has an icon, showSelectedIcon: true and a label with `maxLines: 1, overflow: ellipsis`. A third of about 358 px minus the icon, check and padding leaves too little room for 'Matches only'.

Seen by walkers:

- mobile-identity-profile-08 (mobile; phone 390x844, smallphone 360x740): 'Matches only' is cut to 'Matche...' on every privacy control on phones

Native check (Android 15 emulator): reproduced. Native walker 1: 'Matche…' is truncated on every privacy row, also at font scale 1.3. Native walker 2: Every row reads 'Public | Matches ... | Private' at 1080 px, 420 dpi.

### Expected

M-PRIVACY-01: three tiles with the icon above the label, so the full label shows.

### Steps

- mobile-identity-profile-08: demo11 → Profile → Settings → Privacy.

### Evidence

![UI-064 evidence 1: p-103-privacy.png](img/UI-064-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/mobile/lib/features/privacy/privacy_screen.dart:396-413.

- `apps/mobile/lib/features/privacy/privacy_screen.dart:396`

### Fix

Build a custom 3-tile control (icon over label, Column) or drop the icon below 400 dp (LayoutBuilder) and set `showSelectedIcon: false`. Add a golden or widget test at 360 dp that the label is not ellipsized.

---

<a id="ui-065"></a>

## UI-065 · medium · No Terms, Privacy Policy, Community rules or About section anywhere (TMDB credit only on catalogue pages); sign-up has no consent line on either platform

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** M-SETTINGS-01, M-AUTH-01, M-AUTH-02, W-AUTH-03
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-12; code code-identity-20

### Observed

The mobile Settings hub has Account, Region, Privacy, Blocked users and Log out only ('Verified account and About are added by their owners'; About never was, and Verified account sits inside Account). Neither web Register nor mobile Create account/Welcome show 'By creating an account you agree…'. No route or text for Terms or Privacy Policy exists in either app, and copy.md has no such text.

Seen by walkers:

- mobile-identity-profile-12 (mobile; phone 390x844): No Terms, Privacy Policy, Community rules or About/TMDB attribution anywhere in the app's settings or sign-up

Correction: the TMDB attribution line does exist on the catalogue pages of both clients (TmdbAttribution on film, search, person and Coming Soon; web parts.tsx); what is missing is the About section that carries it with the legal links.

Native check (Android 15 emulator): partly reproduced. No Terms, Privacy Policy, Community rules or About in Settings and no consent line on Create account. But the TMDB attribution line appears on the film page, Search results and person page.

### Expected

M-SETTINGS-01.settings: ABOUT (About Solaris · Version · TMDB and JustWatch, Community rules, Terms and privacy policy) and 'Blocked users · N people'. M-AUTH-01/02 and W-AUTH-03: the consent line.

### Steps

- mobile-identity-profile-12: Open the app → Welcome → Create account; log in → Profile → Settings.

### Evidence

![UI-065 evidence 1: p-84-settings.png](img/UI-065-1.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Not built. The legal texts are missing from design/copy.md too.

- `apps/mobile/lib/features/account/settings_screen.dart:18`
- `apps/web/src/features/identity/RegisterPage.tsx:142`
- `apps/mobile/lib/features/auth/welcome_screen.dart:89`

### Fix

Add the legal texts (copy.md plus static /terms and /privacy web pages, opened in the browser from the app). Add the ABOUT section to settings_screen.dart and the consent line under the Create account buttons on both platforms.

---

<a id="ui-066"></a>

## UI-066 · medium · App Welcome screen has no poster wall or Terms line: an almost empty first screen, left-aligned on tablets

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-01
- **Viewports:** phone 390x844, tablet 820, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-13; code code-identity-21

### Observed

The Column is Spacer, 'SOLARIS', tagline, Spacer, buttons. It has no artwork and its text is left-aligned (crossAxisAlignment.stretch).

Seen by walkers:

- mobile-identity-profile-13 (mobile; phone 390x844, tablet 820): Welcome screen has no poster wall: the first screen is an almost empty black page

Native check (Android 15 emulator): reproduced. Welcome is the SOLARIS wordmark, one sentence and three buttons on an empty black screen; no poster wall or Terms line.

### Expected

M-AUTH-01: a drifting poster wall over the top half, a large centred wordmark, the tagline, buttons and the Terms line.

### Steps

- mobile-identity-profile-13: Open http://localhost:56581/ signed out.

### Evidence

![UI-066 evidence 1: p-01-welcome.png](img/UI-066-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/mobile/lib/features/auth/welcome_screen.dart:52-64 is a minimal layout.

- `apps/mobile/lib/features/auth/welcome_screen.dart:52`

### Fix

Add a poster wall widget (static gradient tiles like the web PosterWall, or seeded posters) in the top half and centre the text. Add the consent line (code-identity-20).

---

<a id="ui-120"></a>

## UI-120 · low · Google button renders in Turkish on the English UI and appears late with no reserved space

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-02, W-AUTH-03, W-ACCOUNT-01
- **Viewports:** desktop 1440, tablet 820, phone 390
- **Sources:** walks web-identity-18; code code-identity-23

### Observed

renderButton is called without `locale`, so GIS follows the browser language. The slot has min-h-11 but nothing marks it while GIS loads.

Seen by walkers:

- web-identity-18 (web; desktop 1440, tablet 820, phone 390): Google button is in Turkish on an English UI and appears 1–2 s late, leaving a gap

### Expected

English UI everywhere. The designed pill shown without a jump.

### Steps

- web-identity-18: Open /login at 1440 and screenshot at 1 s. Open /register and /settings/account (demo01).

### Evidence

![UI-120 evidence 1: login-desktop.png](img/UI-120-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/web/src/features/identity/GoogleButton.tsx:45-54.

- `apps/web/src/features/identity/GoogleButton.tsx:45`
- `apps/web/src/features/identity/google.ts:22`

### Fix

Pass `locale: 'en'` (add it to the GoogleId type in google.ts:22-33). Show a 44 px skeleton pill until the iframe is attached.

---

<a id="ui-121"></a>

## UI-121 · low · Log in uses native validation bubbles, the e-mail is not carried between auth steps, no field autofocuses

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-02, W-AUTH-04, W-AUTH-05
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-21; code code-identity-24

### Observed

The LoginPage form has no noValidate and its inputs are `required`, so the browser bubble appears, unlike Register and Forgot. 'Forgot password?' is a plain Link, so the typed e-mail is lost. CheckInbox 'Change it' opens an empty /register. No autofocus, so the e-mail field is about 9 Tabs away (header plus Google iframe).

Seen by walkers:

- web-identity-21 (web; desktop 1440): Auth forms validate inconsistently and forget the typed e-mail between steps

### Expected

One inline validation style (copy.md), e-mail carried forward, first field focused.

### Steps

- web-identity-21: /login → submit empty. Type an e-mail → click Forgot password?. Register → Check your inbox → Change it.

### Evidence

![UI-121 evidence 1: login-empty-submit.png](img/UI-121-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

LoginPage.tsx:147-175, CheckInboxPage.tsx:114, ForgotPasswordPage.tsx:16.

- `apps/web/src/features/identity/LoginPage.tsx:147`
- `apps/web/src/features/identity/LoginPage.tsx:169`
- `apps/web/src/features/identity/CheckInboxPage.tsx:114`
- `apps/web/src/features/identity/ForgotPasswordPage.tsx:16`

### Fix

noValidate plus emailError and copy texts on Log in. Pass `state={{ email }}` to the Forgot and Change it links and read it as the initial value. Add autoFocus to the first field on auth pages (fine for single-purpose pages).

---

<a id="ui-122"></a>

## UI-122 · low · 'Logging in is paused for a moment' shown next to a 15-minute countdown (web and app, from copy.md)

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-02, M-AUTH-04, M-AUTH-01
- **Viewports:** phone 390
- **Sources:** walks web-identity-22; code code-identity-25

### Observed

The fixed sentence comes from copy.md AUTH and is used in 4 places, while the button counts down 14:57.

Seen by walkers:

- web-identity-22 (web; phone 390): 'Paused for a moment' is followed by a 15-minute countdown

Native check (Android 15 emulator): could not be checked. Skipped on purpose: 6 failed logins trigger the per-IP rate limit shared by the emulator and the other walkers.

### Expected

A sentence that matches Retry-After.

### Steps

- web-identity-22: At /login, try a non-existent e-mail with a wrong password 6 times (390 px).

### Evidence

![UI-122 evidence 1: login-too-many-phone.png](img/UI-122-1.webp)

### Cause

design/copy.md:32 plus the literal strings in the clients.

- `apps/web/src/features/identity/LoginPage.tsx:121`
- `apps/web/src/features/identity/GoogleSignIn.tsx:53`
- `apps/mobile/lib/features/auth/log_in_screen.dart:256`
- `apps/mobile/lib/features/auth/google_parts.dart:109`
- `design/copy.md:32`

### Fix

Change copy.md to 'logging in is paused for {minutes} minutes' (or 'a moment' under 60 s) and build it from retryAfterSeconds on both clients.

---

<a id="ui-123"></a>

## UI-123 · low · After deleting the account the URL becomes '/?index'

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-01, W-ACCOUNT-01
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-23; code code-identity-26

### Observed

LandingPage clears its location state with `navigate('.', { replace: true, state: null })`. On an index route React Router resolves '.' to '?index'.

Seen by walkers:

- web-identity-23 (web; desktop 1440): After deleting the account the URL is '/?index'

### Expected

A clean '/'.

### Steps

- web-identity-23: Settings → Account → Delete account → password → Delete account.

### Evidence

![UI-123 evidence 1: session-after-delete.png](img/UI-123-1.webp)

### Cause

apps/web/src/features/identity/LandingPage.tsx:41.

- `apps/web/src/features/identity/LandingPage.tsx:41`

### Fix

`navigate(location.pathname, { replace: true, state: null })` (or `{ pathname: '/' }`). Assert the URL in LandingPage.test.tsx.

---

<a id="ui-124"></a>

## UI-124 · low · Region is a native select instead of the designed searchable country picker

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SETTINGS-01
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-24; code code-identity-27

### Observed

A native <select> with 8 options. It works, but it has no search, no code chips and no DEFAULT marker. The dropdown also renders in light OS colours (no color-scheme).

Seen by walkers:

- web-identity-24 (web; desktop 1440): Region is a plain native select instead of the designed searchable country picker

### Expected

W-SETTINGS-01.desktop / .searching combobox.

### Steps

- web-identity-24: demo01 → /settings/region.

### Evidence

![UI-124 evidence 1: region-desktop.png](img/UI-124-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

RegionPage.tsx:67-83.

- `apps/web/src/features/identity/RegionPage.tsx:67`

### Fix

With 8 countries, a radio list with a check (no search) is simpler and fixes code-identity-16 too. Update the design accordingly (ADR 0029), or build the combobox.

---

<a id="ui-125"></a>

## UI-125 · low · /welcome/username (first Google sign-up) opens for any signed-in user

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-06
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-25; code code-identity-28

### Observed

The route is guarded only by RequireLogin. WelcomePage does not check that this is a first Google sign-up.

Seen by walkers:

- web-identity-25 (web; desktop 1440): The first-Google-sign-up page /welcome/username opens for any signed-in user

### Expected

W-AUTH-06 only after a first Google sign-in. Others go to Home.

### Steps

- web-identity-25: Log in as demo01 and open /welcome/username.

### Evidence

![UI-125 evidence 1: welcome-desktop.png](img/UI-125-1.webp)

### Cause

routes.tsx:30-38, WelcomePage.tsx:16-23.

- `apps/web/src/features/identity/routes.tsx:32`
- `apps/web/src/features/identity/WelcomePage.tsx:16`

### Fix

Pass `state: { googleCreated: true }` from welcomePath navigation and redirect to `next` when it is absent.

---

<a id="ui-126"></a>

## UI-126 · low · Landing's 'App Store' / 'Google Play' boxes look like buttons but do nothing

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-01
- **Viewports:** desktop 1440, phone 390
- **Sources:** walks web-identity-19; code code-identity-29

### Observed

Inert <span>s with button styling and an aria-label 'Coming to the app stores' on the wrapper only.

Seen by walkers:

- web-identity-19 (web; desktop 1440, phone 390): Landing's 'App Store' and 'Google Play' look like buttons but do nothing

### Expected

Real badges with links, or a plain 'Coming soon to the stores' note.

### Steps

- web-identity-19: Open / as a guest at 1440 or 390 and click App Store.

### Evidence

![UI-126 evidence 1: landing-desktop.png](img/UI-126-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

LandingPage.tsx:71-80.

- `apps/web/src/features/identity/LandingPage.tsx:71`

### Fix

Replace with muted text 'Coming soon to the App Store and Google Play' until links exist.

---

<a id="ui-127"></a>

## UI-127 · low · Conflicting Tailwind size classes make dialog footer buttons unequal (Send report 48 px vs Cancel 40 px)

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-SAFETY-03, W-SAFETY-01, W-ACCOUNT-01, W-NIGHT-04
- **Viewports:** desktop
- **Sources:** walks web-screenings-26; code code-identity-32

### Observed

`${buttonStyles.primary} h-10` adds h-10 to a string that already has h-12. Which wins depends on stylesheet order, not class order, so h-12 stays. Cancel uses `small` (h-10). The same applies to `${buttonStyles.small} border-0 bg-rose-700` (border vs border-0).

Seen by walkers:

- web-screenings-26 (web; desktop): The Report Movie Night dialog's Cancel and Send buttons have different heights and baselines

### Expected

Same-size buttons in a dialog footer.

### Steps

- web-screenings-26: As demo08 open a night → ⋯ → Report Movie Night.

### Evidence

![UI-127 evidence 1: d-35-demo08-night-report-dialog.png](img/UI-127-1.webp)

### Cause

ReportDialog.tsx:224, BlockedUsersPage.tsx:204, AccountDialogs.tsx:92/179/AccountPage.tsx:179.

- `apps/web/src/features/identity/ReportDialog.tsx:224`
- `apps/web/src/features/identity/BlockedUsersPage.tsx:204`
- `apps/web/src/features/identity/AccountDialogs.tsx:92`
- `apps/web/src/features/identity/styles.ts:5`

### Fix

Add explicit variants (`primarySmall`, `dangerSmall`) to identity/styles.ts instead of appending overrides, or adopt tailwind-merge.

---

<a id="ui-128"></a>

## UI-128 · low · Design: with My cinema Private, every section still shows '✓ Public' as its main state

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-PRIVACY-01
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-27; code code-identity-37

### Observed

The code follows D11: the section keeps its own choice and shows a small amber 'Limited by profile: Private'.

Seen by walkers:

- web-identity-27 (web; desktop 1440): With 'My cinema' set to Private, sections still show '✓ Public' next to 'Limited by profile'

### Expected

The effective visibility is the primary signal.

### Steps

- web-identity-27: demo01 → /settings/privacy → My cinema: Private (then set it back to Public).

### Evidence

![UI-128 evidence 1: privacy-profile-private-desktop.png](img/UI-128-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

design/web/auth-settings.dc.html D11, implemented in PrivacyPage.tsx:237-242.

- `apps/web/src/features/identity/PrivacyPage.tsx:237`

### Fix

Redraw D11: dim the section choices and show 'Now: Private (applies when your cinema is public)'.

---

<a id="ui-129"></a>

## UI-129 · low · Design: the phone Account frame (W-ACCOUNT-01.phone, D2) is itself broken

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-ACCOUNT-01
- **Viewports:** phone 360 (design)
- **Sources:** walks web-identity-28; code code-identity-38

### Observed

In D2 at 360 px the title overlaps arrow_back, rows wrap word by word, and Change overlaps Username.

Seen by walkers:

- web-identity-28 (web; phone 360 (design)): The design's phone Account frame is itself broken and cannot guide the build

### Expected

A stacked-row phone frame like D14.

### Steps

- web-identity-28: Open design/web/auth-settings.dc.html#W-ACCOUNT-01.phone.

### Evidence

![UI-129 evidence 1: f-W-ACCOUNT-01.phone.png](img/UI-129-1.webp)

### Cause

design/web/auth-settings.dc.html D2.

- `design/screen-map.md:335`

### Fix

Redraw D2 in the design PR (ADR 0029).

---

<a id="ui-130"></a>

## UI-130 · low · App shows unexpected server errors (500, 403…) as a field error under Password or Username

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** mobile · **Kind:** error · **Verdict:** PLAUSIBLE
- **Screens:** M-AUTH-02, M-ACCOUNT-02
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-41

### Observed

create_account_screen's `default: _passwordError = sentence(failure.message)` and change_username's `default: _error = sentence(failure.message)` put any unexpected message (for example 'Internal error.') under a field, as if the user typed something wrong.

Native check (Android 15 emulator): could not be checked. Code-review finding; 500 or 403 answers cannot be provoked from the app without changing the server.

### Expected

A general 'Couldn't load this. Check your connection and try again.' banner, as the web does (copy.failed).

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

- (walker/reviewer note) code reading

### Cause

apps/mobile/lib/features/auth/create_account_screen.dart:123-124 and change_username_screen.dart:76-77.

- `apps/mobile/lib/features/auth/create_account_screen.dart:123`
- `apps/mobile/lib/features/account/change_username_screen.dart:76`

### Fix

Map only `validation` to fields and show a general banner for the default case.

---

<a id="ui-131"></a>

## UI-131 · low · Forgot password ignores 429: a rate-limited send says 'Couldn't load this' instead of a wait

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** function · **Verdict:** PLAUSIBLE
- **Screens:** W-AUTH-05
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-42

### Observed

The catch maps only `validation`. A rate-limited answer falls through to copy.failed, which tells the user to check their connection, and nothing stops repeated sends.

### Expected

'Try again in m:ss' like Log in, Register and Reset (useCountdown).

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

- (walker/reviewer note) code reading

### Cause

apps/web/src/features/identity/ForgotPasswordPage.tsx:30-37.

- `apps/web/src/features/identity/ForgotPasswordPage.tsx:30`

### Fix

Handle `rate_limited` with useCountdown(retryAfterSeconds) on the button.

---

<a id="ui-132"></a>

## UI-132 · low · A privacy change made while another is saving is silently dropped

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** PLAUSIBLE
- **Screens:** W-PRIVACY-01
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-43

### Observed

save() returns early when `pending !== null`. The controlled radio snaps back with no message, so a quick second click (for example Diary right after Reviews) looks accepted but is lost.

### Expected

Every user action gets feedback. Queue the change or announce 'Still saving…'.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

- (walker/reviewer note) code reading

### Cause

apps/web/src/features/identity/PrivacyPage.tsx:70-72 (deliberate, to keep order).

- `apps/web/src/features/identity/PrivacyPage.tsx:72`

### Fix

Queue the latest change per field and send it after the pending one resolves (order stays serial), or show a polite live-region message.

---

<a id="ui-133"></a>

## UI-133 · low · Design: no way to find a specific user by username, so a known friend cannot be reached

- **Area:** identity · **Owner:** `eemreyazc` (with akifdundar, Ysk18) · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** M-SEARCH-02, W-SEARCH-02, M-TWINS-02
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-23; code code-discovery-35

### Observed

Search covers films and cast/crew only (GET /api/films, /api/people). Another user's cinema is reachable only via twins, shared rooms or lists, so a known friend cannot be found or sent a match request.

Seen by walkers:

- mobile-discovery-social-23 (mobile; phone 390x844): Design gives no way to find a specific user

Native check (Android 15 emulator): reproduced. Search finds only films and people; demo23 had no way to reach demo24's cinema even after matching (Matches row inert).

### Expected

A user search (by username) in Search, or a share-my-cinema link, so social flows have an entry point other than the algorithm.

### Steps

- mobile-discovery-social-23: Try to reach a friend's cinema (e.g. demo15) when you don't share a room and they are not in your twins list.

### Evidence

![UI-133 evidence 1: p-search-nol.png](img/UI-133-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/catalog/search_screen.dart:59`
- `apps/web/src/features/catalog/SearchBox.tsx:18`

### Fix

Design decision first (design/ + identity owner): add a USERS section to the search results backed by an identity search endpoint that respects block/privacy (hidden users not returned), rate limited and paged.

Co-owners to involve: akifdundar, Ysk18.

---

<a id="ui-159"></a>

## UI-159 · medium · After about 30 page loads a minute from one IP, the web app signs the user out with no message (a 429 on the startup refresh is treated as 'no session')

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-AUTH-02
- **Viewports:** desktop 1440
- **Sources:** walks gap-cov-01

### Observed

A logged-in demo22 reloaded /notifications 34 times. From the 31st load on, POST /api/auth/refresh answered 429, and the page showed the guest header (Log in / Create account) and 'Log in to see your notifications.' The session cookie was still valid: 61 s later a reload showed `demo22` again. The same path runs for a network error on startup (offline), so a page opened offline also looks logged out. A class or demo behind one NAT address, where every page load or new tab costs one refresh, reaches the limit quickly.

Seen by walkers:

- gap-cov-01 (pass 2; web; desktop 1440): After about 30 page loads a minute from one IP, the web app signs the user out with no message (a 429 on the startup refresh is treated as 'no session')

### Expected

A temporary failure (429, offline) on the startup refresh keeps the session unknown and says so (a W-SYSTEM-03-style banner, 'Too many requests, retrying…') and retries after Retry-After, instead of showing the guest UI. The per-IP refresh quota should also suit many users behind one address.

### Steps

- gap-cov-01: Log in as demo22 on http://localhost:56580. Reload any page about 31 times within a minute. The header switches to Log in / Create account and member pages say 'Log in to see…'. Wait 60 s and reload: logged in again.

### Evidence

![UI-159 evidence 1: after-30-reloads.png](img/UI-159-1.webp)

### Cause

`refreshOnce` sends a 429 and a network failure to `keepSessionAfter` (apps/web/src/api/session.ts:191-192, 205-206), whose comment says it keeps a known session, but it calls `signOutLocally()` whenever the session is still `unknown` (session.ts:217-220), which it always is on a fresh page load. The quota is RefreshPerIp = 30 per minute (crates/identity/src/rate_limit.rs:213), keyed on the real client IP behind Caddy.

- `apps/web/src/api/session.ts:217`
- `apps/web/src/api/session.ts:205`
- `crates/identity/src/rate_limit.rs:213`

### Fix

On 429 or a network error during startup, keep status `unknown` (protected pages keep waiting), show a reconnecting/limited state, and retry after `retryAfterSeconds` (or on `online`). Add a Vitest case for startup 429 and offline. Revisit RefreshPerIp (raise it, or key it on the refresh cookie's session as well) and record the change in docs/security.md.

---

<a id="ui-160"></a>

## UI-160 · medium · Landing page ships three dashed placeholder boxes reading 'APP SCREENSHOT · CINEMA PROFILE / FILM TWINS / MOVIE NIGHT RESULT'

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-AUTH-01
- **Viewports:** 1600x1000, 1024x768, 360
- **Sources:** walks gap-cov-02

### Observed

The first page every guest sees (/, logged out) shows three large empty dashed boxes captioned 'APP SCREENSHOT · CINEMA PROFILE', 'APP SCREENSHOT · FILM TWINS' and 'APP SCREENSHOT · MOVIE NIGHT RESULT' above the feature texts, at 1600, 1024 and phone widths.

Seen by walkers:

- gap-cov-02 (pass 2; web; 1600x1000, 1024x768, 360): Landing page ships three dashed placeholder boxes reading 'APP SCREENSHOT · CINEMA PROFILE / FILM TWINS / MOVIE NIGHT RESULT'

### Expected

Real screenshots or illustrations of the designed screens, or no image slot. The landing artboards (design/web/shell.dc.html C1/C2) note 'app screenshots (placeholders to fill with the designed screens)', so the design itself still has to supply them; screen-map.md links W-AUTH-01 to home-notifications.dc.html, where only a pointer exists.

### Steps

- gap-cov-02: Log out and open http://localhost:56580/ at 1600x1000 or 1024x768, then scroll to the three feature cards.

### Evidence

![UI-160 evidence 1: anon-w1600-_.png](img/UI-160-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/web/src/features/identity/LandingPage.tsx:7-24 builds the three feature sections with the placeholder captions copied from design/web/shell.dc.html:186/211 ('placeholders to fill with the designed screens'). Nothing filled them. design/screen-map.md:360 points W-AUTH-01 at home-notifications.dc.html instead of shell.dc.html C1/C2.

- `apps/web/src/features/identity/LandingPage.tsx:7`
- `design/web/shell.dc.html:211`
- `design/screen-map.md:360`

### Fix

Export three app screenshots (or design-system illustrations) into apps/web/public and use them with alt text, or remove the image slot until they exist. Fix the screen-map link to shell.dc.html#W-AUTH-01 and replace the placeholders in the artboard (ADR 0029).

---

<a id="ui-162"></a>

## UI-162 · low · Restarting the app while suspended shows Welcome (as if logged out) instead of the suspended screen

- **Area:** identity · **Owner:** `eemreyazc` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-08, M-SYSTEM-02
- **Viewports:** phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-scen-08

### Observed

gsc_emir was suspended while logged in to the app and the suspended screen appeared. After a reload the app opened on Welcome ('Log in with e-mail / Create account') with no word about the suspension. Only after logging in again did the suspended screen appear. A normal user's session survives the same reload.

Seen by walkers:

- gap-scen-08 (pass 2; mobile; phone 390 (app)): Restarting the app while suspended shows Welcome (as if logged out) instead of the suspended screen

Native check (Android 15 emulator): reproduced. gizem on the suspended screen → force-stop + relaunch → Welcome (looks logged out).

### Expected

M-AUTH-08: a suspended user who opens the app sees the suspended screen, not a silent sign-out.

### Steps

- gap-scen-08: 1) gsc_emir is logged in to the app and gets suspended; the suspended screen appears. 2) Reload or restart the app. 3) Log in again.

### Evidence

![UI-162 evidence 1: s4-m-emir-after-suspend-reload.png](img/UI-162-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`SessionController.markSuspended` (apps/mobile/lib/core/session/session_controller.dart:212-218) clears the stored tokens and keeps `suspended` only in memory, and the suspension ends the server sessions anyway. On start `restore()` (session_controller.dart:85-92) finds no tokens and goes to signedOut, so the router (router.dart:62-69) shows Welcome.

- `apps/mobile/lib/core/session/session_controller.dart:212`
- `apps/mobile/lib/core/session/session_controller.dart:85`

### Fix

Store a 'suspended' marker (no token, no personal data beyond the flag) in the token store when marking suspended, and let `restore()` return to `SessionStatus.suspended` until the user taps Log out or logs in successfully. Add a widget test for restart while suspended.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-171"></a>

## UI-171 · low · App: logging in again after the session ended always goes to Home, not back to the screen the user opened

- **Area:** identity · **Owner:** `eemreyazc` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-04, M-LISTS-04, M-NIGHT-03
- **Viewports:** smallphone 360
- **Sources:** walks gap-cov-10

### Observed

With the session ended, opening /#/lists/<id> shows Log in with 'You've been logged out…'. After logging in, the app lands on /#/home and the list is lost. Cold-start deep links while signed in do work. The web returns users through /login?next=… (RequireLogin).

Seen by walkers:

- gap-cov-10 (pass 2; mobile; smallphone 360): App: logging in again after the session ended always goes to Home, not back to the screen the user opened

Native check (Android 15 emulator): could not be checked. The native app has no deep links (apps/mobile/CLAUDE.md), so there is no 'screen the user opened' to return to; session expiry was not forced.

### Expected

After M-AUTH-04 succeeds, return to the screen that sent the user to Log in (the night, room or list from a notification or link), as the web does.

### Steps

- gap-cov-10: In the app, open a deep link (list, night or room) after the session expired or after 'Log out of all devices' elsewhere. Log in.

### Evidence

![UI-171 evidence 1: sp-list-detail.png](img/UI-171-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`redirectFor` (apps/mobile/lib/app/router.dart:52-76) sends a signed-out user on a member path to Log in or Welcome without remembering the path, and sends a signed-in user on a public path to `Routes.home`.

- `apps/mobile/lib/app/router.dart:63`
- `apps/mobile/lib/app/router.dart:71`

### Fix

Carry the requested location as a `from` query parameter (same-app paths only, like the web's safeNext) when redirecting to Log in/Welcome, and redirect to it instead of Home after sign-in. Add router unit tests.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-176"></a>

## UI-176 · low · E-02 heading breaks 'e-mail' at the hyphen ('…with your e-' / 'mail'), in the design and the sent mail

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** E-02, E-01
- **Viewports:** 640, 360
- **Sources:** walks gap-cov-17

### Observed

The 'Someone tried to sign up with your e-mail' heading wraps as 'e-' / 'mail' at 640 px; the design file does the same. The other mails (E-01, E-03, E-04) match their design and their links work.

Seen by walkers:

- gap-cov-17 (pass 2; both; 640, 360): E-02 heading breaks 'e-mail' at the hyphen ('…with your e-' / 'mail'), in the design and the sent mail

Native check (Android 15 emulator): could not be checked. E-mail template (Mailpit), not an app screen.

### Expected

'e-mail' kept together in headings (non-breaking hyphen U+2011).

### Steps

- gap-cov-17: Register with an already verified address (demo23@solaris.test) and open the mail in Mailpit at 640 px.

### Evidence

### Cause

crates/identity/src/mail/templates/attempt.html:38 and design/email/attempt.html use a plain hyphen in a 24 px heading in a 560 px column, so the browser may break after it.

- `crates/identity/src/mail/templates/attempt.html:38`

### Fix

Use 'e&#8209;mail' in the headings of the mail templates and design/email (keep the plain text versions unchanged).

---

<a id="ui-180"></a>

## UI-180 · medium · Auth forms and the room do not make room for the keyboard: the pinned submit dock squeezes the form ('BOTTOM OVERFLOWED' in landscape, hidden field, error cut in half in portrait)

- **Area:** identity · **Owner:** `eemreyazc` (with tahacali, itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-04, M-AUTH-02, M-CHAT-10
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator), Pixel 7 2400x1080 landscape (Android 15 emulator)
- **Sources:** walks native1-03, native2-11

### Observed

Landscape, Log in with the keyboard open: the scrollable form shrinks to nothing; only the back arrow and the pinned 'Log in' stay, the E-mail field being typed in is off screen and Flutter paints 'BOTTOM OVERFLOWED BY 62 PIXELS'. Without the keyboard the Password field is cut in half and 'Forgot password?' is not visible. Room in landscape with the keyboard: the timeline disappears, the composer is clipped and 'BOTTOM OVERFLOWED BY 6.1 PIXELS' shows. Portrait, Create account after an empty submit: the keyboard opens, 'Create account' stays pinned above it, the scroll area ends at the button, so the username error 'Use 3–30 lowercase letters, numbers or _.' is cut through the middle and Password is hidden until the user scrolls.

Code: AuthForm (auth_parts.dart:61-118) is a Column of Expanded(SingleChildScrollView) plus a fixed dock (SubmitButton, AuthLink) under it; with adjustResize the dock keeps its full height and the Expanded gets what is left (zero in landscape). Nothing scrolls the first invalid field into view after submit. The app does not lock orientation (no setPreferredOrientations anywhere), so auto-rotate lands here. The stripes show only in debug builds; a release build clips silently.

Seen by walkers:

- native1-03 (native; Pixel 7 Android 15, landscape): In landscape the keyboard collapses Log in and Room: 'BOTTOM OVERFLOWED' stripes, and the field being typed in is hidden
- native2-11 (native; Pixel 7 Android 15): Create account with the keyboard open: the pinned button covers the form and cuts an error line in half

### Expected

The design draws phones in portrait only. The focused field and its error stay visible above the keyboard, with no overflow; errors are never clipped.

### Steps

- native1-03: Rotate to landscape (settings put system user_rotation 1). Open Log in and tap E-mail. Separately, open a room and tap the composer.
- native2-11: Welcome → Create account → tap Create account with empty fields.

### Evidence

![UI-180 evidence 1: 74-land-login-kb.png](img/UI-180-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

A pinned dock below an Expanded scroll view, no portrait lock, and no scroll-to-error after submit.

- `apps/mobile/lib/features/auth/auth_parts.dart:61`
- `apps/mobile/lib/features/auth/auth_parts.dart:100`
- `apps/mobile/lib/features/auth/create_account_screen.dart:186`

### Fix

Lock phones to portrait in main.dart (SystemChrome.setPreferredOrientations([portraitUp]) when the shortest side < 600 dp; tablets keep rotation), which also settles UI-188. In AuthForm, move the dock into the scroll view when MediaQuery.viewInsetsOf(context).bottom > 0 (or always, with the button at the end of the form), and after a failed submit focus the first invalid field and call Scrollable.ensureVisible on it. If landscape stays allowed, make the room's header/composer fit a 1080 px-tall viewport. Add widget tests at 800x400 with a keyboard inset.

Co-owners to involve: tahacali, itu-itis23-ciftcia22.

---

<a id="ui-181"></a>

## UI-181 · medium · Auth links replace the stack: Log in opened from Create account has no back stack, so system Back closes the app while the on-screen arrow goes to Welcome

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-04, M-AUTH-02, M-AUTH-01, M-AUTH-03
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-06

### Observed

Logged out: Welcome → Create account → 'Log in' (in 'Already have an account? Log in') → system Back closes the app. The link uses context.go(Routes.logIn), and the auth routes are top-level GoRoutes, so the stack becomes [Log in]. The in-app arrow hides this with canPop() ? pop() : go(welcome), so the arrow and system Back disagree. Check inbox uses the same go() for its Log in and Create account links. Welcome → Log in → Back correctly returns to Welcome.

Seen by walkers:

- native1-06 (native; Pixel 7 Android 15): Log in opened from Create account's 'Log in' link has no back stack: system back closes the app, while the on-screen arrow goes to Welcome

### Expected

System Back and the back arrow do the same thing: return to the previous auth screen or Welcome; never leave the app from inside the auth flow.

### Steps

- native1-06: Logged out: Welcome → Create account → tap 'Log in' → press system Back.

### Evidence

### Cause

context.go between sibling top-level auth routes throws away Welcome under them.

- `apps/mobile/lib/features/auth/create_account_screen.dart:170`
- `apps/mobile/lib/features/auth/log_in_screen.dart:147`
- `apps/mobile/lib/features/auth/check_inbox_screen.dart:120`
- `apps/mobile/lib/features/auth/check_inbox_screen.dart:134`
- `apps/mobile/lib/features/auth/check_inbox_screen.dart:140`
- `apps/mobile/lib/app/router.dart:126`

### Fix

Use context.pushReplacement(Routes.logIn) (keeps Welcome below), or nest Log in / Create account / Check inbox under the Welcome GoRoute so go() builds Welcome beneath them. Then the arrow can be a plain pop. Add a router test: Welcome → Create account → Log in → handlePopRoute() lands on Welcome.

---

<a id="ui-187"></a>

## UI-187 · medium · Privacy says 'nobody else can see' your ratings while the Diary that shows them is Public (design, copy.md, web and app)

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-PRIVACY-01, W-PRIVACY-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-04

### Observed

Under SECTIONS the line 'Your ratings still help us find your film twins, but nobody else can see them.' appears whenever 'Use my ratings for film twins' is on, also with Diary = Public, while the same screen says Diary 'covers entries, watched shelves and individual ratings' and 'Everyone can see it, even without logging in.' The statement is false in the default state.

Code: privacy_screen.dart:212-218 shows it for settings.useRatingsForTwins regardless of the diary level; web PrivacyPage.tsx:163 always shows it in the intro. Both follow copy.md (M-PRIVACY-01 / W-PRIVACY-01 Info row) and the design frames (mobile/privacy-safety.dc.html, web/auth-settings.dc.html), which show it unconditionally.

Seen by walkers:

- native2-04 (native; Pixel 7 Android 15): Privacy says 'nobody else can see' your ratings while the Diary that shows them is Public

### Expected

Show the reassurance only when ratings are actually hidden (Diary Private, or a 'Matches only' wording), otherwise say who can see them; fix the design and copy.md first.

### Steps

- native2-04: Profile → Settings → Privacy with Diary = Public (demo24).

### Evidence

![UI-187 evidence 1: 70-privacy.png](img/UI-187-1.webp)

### Cause

The copy was written for 'the twin computation does not expose ratings', but reads as 'your ratings are private'.

- `apps/mobile/lib/features/privacy/privacy_screen.dart:212`
- `apps/web/src/features/identity/PrivacyPage.tsx:163`
- `design/copy.md:76`

### Fix

Change copy.md and both design frames, e.g. 'Film twins use your ratings. Who can see them follows your Diary level: {level}.' (or show the current text only when Diary is Private). Update privacy_screen.dart, PrivacyPage.tsx and their tests (PrivacyPage.test.tsx:102).

---

<a id="ui-189"></a>

## UI-189 · low · Keyboard Enter does not move to the next field: Create account loses focus after Username, and the create forms only close the keyboard

- **Area:** identity · **Owner:** `eemreyazc` (with itu-itis23-ciftcia22, tahacali) · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-02, M-EVENT-01, M-NIGHT-02, M-CHAT-04
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-10

### Observed

Create account: Next from E-mail goes to Username, but Next from Username closes the keyboard and focuses nothing; Password is skipped. New Film Event (venue, address, links), New room (name) and New Movie Night (title): the action key is 'Done' and only closes the keyboard.

Code: create_account_screen.dart:189-211 gives E-mail and Username no onSubmitted, so TextInputAction.next falls back to default focus traversal, which from Username lands on a non-text control (the password field's show/hide button) instead of _passwordFocus. create_event_screen.dart _field (99-115), create_room_screen.dart and create_night_screen.dart set neither textInputAction nor onSubmitted.

Seen by walkers:

- native1-10 (native; Pixel 7 Android 15): Keyboard Enter does not move to the next field: create forms close the keyboard, and Create account loses focus after Username

### Expected

Next moves to the following field and the last field submits, as on Log in and Forgot password.

### Steps

- native1-10: Create account: type an e-mail, Next, type a username, Next. New Film Event / New room / New Movie Night: type in the first field and press the action key.

### Evidence

![UI-189 evidence 1: 70-register-kb-password.png](img/UI-189-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Next relies on default traversal; the create forms never set an action.

- `apps/mobile/lib/features/auth/create_account_screen.dart:200`
- `apps/mobile/lib/features/screenings/create_event_screen.dart:99`
- `apps/mobile/lib/features/chat/create_room_screen.dart`
- `apps/mobile/lib/features/screenings/create_night_screen.dart`

### Fix

Create account: onSubmitted: (_) => _usernameFocus.requestFocus() on E-mail and (_) => _passwordFocus.requestFocus() on Username. Create forms: textInputAction.next with explicit FocusNodes, done + submit on the last field.

Co-owners to involve: itu-itis23-ciftcia22, tahacali.

---

<a id="ui-192"></a>

## UI-192 · low · 'Google sign-in was cancelled.' snackbar covers the 'Create account' button on Welcome for 4 s

- **Area:** identity · **Owner:** `eemreyazc` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-01, M-AUTH-02
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-14

### Observed

After backing out of Google's account flow the app returns to Welcome with the floating snackbar 'Google sign-in was cancelled.', which is graceful (no error state), but the snackbar sits over the 'Create account' button for its whole 4 s. (On the emulator without a Google account Credential Manager went straight into Android's add-account setup; that part is the device setup, see Dropped.)

Code: google_parts.dart:130-138 shows a floating SnackBar via ScaffoldMessenger; Welcome's buttons are pinned to the bottom (welcome_screen.dart), so the default snackbar position overlaps the last one.

Seen by walkers:

- native1-14 (native; Pixel 7 Android 15): Google sign-in without a device account goes straight into Android's 'add account' setup; cancelling is handled, but the snackbar covers 'Create account'

### Expected

Cancel handled as now; the message does not cover an action: inline under the Google button, or a snackbar raised above the buttons.

### Steps

- native1-14: On the Play image without a Google account, tap 'Continue with Google' on Welcome, then press Back out of Google's screens.

### Evidence

![UI-192 evidence 1: 68-google-cancel-a.png](img/UI-192-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Default floating snackbar position over bottom-pinned buttons.

- `apps/mobile/lib/features/auth/google_parts.dart:130`
- `apps/mobile/lib/features/auth/welcome_screen.dart:34`

### Fix

Show the cancelled note inline under the Google button (GoogleProblem-style), or give the SnackBar a bottom margin equal to the button stack height.

---
