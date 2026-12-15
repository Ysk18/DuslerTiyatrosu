# UI/UX review 2026-12: mobile-shell findings (8)

Back to the [summary](README.md).

<a id="ui-067"></a>

## UI-067 · medium · Mobile app stretches edge to edge on tablets: no content width cap anywhere

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-AUTH-01, M-PRIVACY-01, M-PROFILE-02, M-DIARY-04
- **Viewports:** tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-19; code code-identity-22

### Observed

No ConstrainedBox or maxWidth in the shell or in the auth, account and privacy screens (only account_parts.dart:113 caps one sheet). At 820 dp the buttons and segments are 770 px wide and the favourites are huge.

Seen by walkers:

- mobile-identity-profile-19 (mobile; tablet 820x1180): On a tablet (820) every screen stretches edge to edge: giant favourites, 770 px buttons, no content width

Native check (Android 15 emulator): reproduced. With wm density 210 (≈820 dp wide, then reset): Profile and Coming Soon stretch edge to edge, four huge empty frames, six-column Watched grid, 2-column posters about 510 px wide.

### Expected

A centred readable column of about 600 dp (the design draws only phone artboards).

### Steps

- mobile-identity-profile-19: Open the app at 820×1180, log in as demo11, visit Profile, Diary and Privacy.

### Evidence

![UI-067 evidence 1: t-04-mycinema.png](img/UI-067-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/mobile/lib/app/app.dart:40 builder adds only NotificationBanner.

- `apps/mobile/lib/app/app.dart:40`

### Fix

In MaterialApp.builder wrap the child in `Center(child: ConstrainedBox(constraints: BoxConstraints(maxWidth: 600), child: child))` for widths > 700, or apply it per Scaffold body through a shared `ContentWidth` widget so app bars stay full-width.

---

<a id="ui-134"></a>

## UI-134 · low · App semantics: the director name is a tappable text with no button role ('Back Back' labels not seen natively)

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` (with akifdundar, itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** M-FILM-01, M-CHAT-01, M-NIGHT-03, M-EVENT-02, M-NOTIF-01, M-CHAT-10
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-20, mobile-screenings-nav-17; code code-discovery-31

### Observed

Genres are Material Chip widgets (display only) that look tappable; the Flutter web build exposed them as checkbox/not checked, the native build does not (see Dropped). The director name is a Text in a GestureDetector: no button role, no focus, a text-height tap target. (Half-star 24 px targets belong to the diary rating control; Rooms action chips to chat.)

Seen by walkers:

- mobile-discovery-social-20 (mobile; phone 390x844): Action chips and static genre chips are announced as unchecked checkboxes; half-star targets are 24 px wide
- mobile-screenings-nav-17 (mobile; phone 390x844): Back button announced 'Back Back'; participant chips announced as checkboxes

Native check (Android 15 emulator): partly reproduced. Natively the film page's genre chips are plain Views (not checkable) and the Rooms/Messages segments expose a selected state, so the 'checkbox' announcements were Flutter-web semantics. The director name 'Christopher Nolan' is a clickable View with no button role (reproduced). Related new findings: UI-185 (bell/Filters labelled only with a number) and UI-194 (rating control).

### Expected

Display genres as plain text or as links to a genre search; links announced as buttons with ≥48 dp targets.

### Steps

- mobile-discovery-social-20: Inspect the semantics of Rooms → Create / Join code / Discover, the genre chips on the film page, and C-RATING-CONTROL.
- mobile-screenings-nav-17: demo17: open the night detail from the room card and inspect the semantics tree (flutterNodes).

### Evidence

![UI-134 evidence 1: p-rooms-0.png](img/UI-134-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/catalog/film_screen.dart:227`
- `apps/mobile/lib/features/catalog/film_screen.dart:189`

### Fix

Replace Chip with ActionChip that opens Search filtered by that genre (or a Text); wrap the director in Semantics(button: true, link: true) + InkWell with padding to 48 dp.

Co-owners to involve: akifdundar, itu-itis23-ciftcia22.

---

<a id="ui-135"></a>

## UI-135 · low · Destructive confirmations are styled differently outside identity

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` (with eemreyazc) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-DIARY-04, M-PROFILE-04, M-ACCOUNT-01, M-SAFETY-03
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-22; code code-identity-35

### Observed

Identity's sheets use SubmitButton(destructive: true), the outlined dangerText style (Delete account, Log out everywhere, Log out). The diary Delete is a TextButton and profile's Discard is a filled pill. Unblock is a filled accent primary, which is right because unblocking is not destructive.

Seen by walkers:

- mobile-identity-profile-22 (mobile; phone 390x844): Destructive confirmations are styled four different ways

Native check (Android 15 emulator): reproduced. Diary 'Delete this entry?' is a dialog with Delete in the same coral text style as Cancel; Leave room is a bottom sheet with full-width buttons; Cancel event is a dialog 'Keep it / Cancel event'. Three patterns.

### Expected

One destructive style (design: 'Destructive outline').

### Steps

- mobile-identity-profile-22: Trigger each confirmation listed.

### Evidence

![UI-135 evidence 1: p-38-entry-delete-confirm.png](img/UI-135-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Each area builds its own dialog actions instead of using auth_parts.dart SubmitButton(destructive) or a shared ConfirmSheet.

- `apps/mobile/lib/features/auth/auth_parts.dart:412`
- `apps/mobile/lib/features/safety/blocked_users_screen.dart:249`

### Fix

Move SubmitButton/SheetButton into a shared core/widgets file and use it for the diary and profile confirmations. Owners: diary/profile.

Co-owners to involve: eemreyazc.

---

<a id="ui-177"></a>

## UI-177 · high · The app launches as the Flutter template: white window with the Flutter logo, the Flutter launcher icon, then a bare 'SOLARIS' text screen with dark status-bar icons

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-SYSTEM-02, M-AUTH-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-01

### Observed

A cold start shows about 2–3 s of a plain white window with the blue Flutter logo, then a Flutter-drawn near-black screen with only the word SOLARIS and dark-grey status-bar icons that are hard to see, then Welcome. The launcher icon is the default Flutter logo, so the home screen and Google's 'Choose an account to continue to Solaris' dialog show it too.

Code: res/drawable/launch_background.xml is the template's white layer list and values/styles.xml uses Theme.Light (Android 12+ draws its system splash from the launcher icon, hence the Flutter logo on white). mipmap-*/ic_launcher.png are the template icons. LaunchScreen (launch_screen.dart:11-17) is a Scaffold with only Text('SOLARIS'): no AppBar, so no SystemUiOverlayStyle is set and the Theme.Light status-bar icons stay dark; AppBarTheme sets no systemOverlayStyle either. There is no 'YOUR OWN SMALL CINEMA' line and no fade.

Seen by walkers:

- native1-01 (native; Pixel 7 Android 15): Launch shows the Flutter template: white screen with the Flutter logo, the Flutter launcher icon, and a bare 'SOLARIS' splash with dark status-bar icons

### Expected

M-SYSTEM-02.splash (design/mobile/notifications.dc.html S1): native splash with the solar disc on surface-0, the wordmark fading in (300 ms) on the Flutter side, the 'YOUR OWN SMALL CINEMA' line, light status-bar icons throughout; reduced motion static. App identity (notifications.dc.html section E): the solar disc with film-strip lines as the app icon.

### Steps

- native1-01: Force-stop app.solaris.solaris, start it from the launcher (am start), screenshot every 0.6 s. Look at the home-screen icon. Tap 'Continue with Google' and look at the account chooser.

### Evidence

![UI-177 evidence 1: 01-launch-t2.png](img/UI-177-1.webp)

![UI-177 evidence 2: 01-launch-0s.png](img/UI-177-2.webp)

![UI-177 evidence 3: 06-back-from-rooms.png](img/UI-177-3.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The Android launch resources and icons were never replaced after `flutter create`, and the Flutter launch screen is a placeholder.

- `apps/mobile/android/app/src/main/res/drawable/launch_background.xml:4`
- `apps/mobile/android/app/src/main/res/values/styles.xml:4`
- `apps/mobile/android/app/src/main/res/values-night/styles.xml:4`
- `apps/mobile/android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png`
- `apps/mobile/lib/features/system/launch_screen.dart:11`
- `apps/mobile/lib/theme/solaris_theme.dart:83`

### Fix

Export the disc from design/ as an adaptive icon (foreground + surface-0 background) for mipmap-anydpi-v26 and the legacy sizes (flutter_launcher_icons, or by hand). Set launch_background.xml to surface-0 with the disc centred, and add values-v31/styles.xml (and values-night-v31) with android:windowSplashScreenBackground = surface-0 and windowSplashScreenAnimatedIcon = the disc, using the Theme.Black/NoTitleBar parent in both day and night so the window is dark. Build LaunchScreen as in M-SYSTEM-02 (wordmark fade 300 ms, tagline, reduced-motion static) inside AnnotatedRegion<SystemUiOverlayStyle>(value: SystemUiOverlayStyle.light), and set systemOverlayStyle: SystemUiOverlayStyle.light in AppBarTheme. A debug cold start took 7.0 s; judge timing only on a release build.

---

<a id="ui-179"></a>

## UI-179 · medium · Android Back on the Search, Rooms or Profile tab closes the app instead of returning to Home, and reopening starts over on Home

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** C-BOTTOM-NAV, M-SEARCH-02, M-CHAT-01, M-PROFILE-02
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-05, native2-01

### Observed

One system Back from the root of any tab other than Home leaves the app and shows the launcher, even with a search query and results on screen. Flutter finishes the activity, so reopening cold-starts on an empty Home for about 2 s; the tab, query and results are gone. Walker 2 hit this three times by accident and each next tap landed in another app (Google Lens, Google).

Code: AppShell (app_shell.dart:24-46) is a Scaffold around the StatefulNavigationShell with no PopScope/BackButtonListener. At a branch root nothing can pop, so the root navigator lets the route pop and Flutter calls SystemNavigator.pop. No PopScope exists in lib/app.

Seen by walkers:

- native1-05 (native; Pixel 7 Android 15): System back on the Search, Rooms or Profile tab closes the app at once, and reopening starts over on Home
- native2-01 (native; Pixel 7 Android 15): System Back on the Rooms, Search or Profile tab closes the app instead of returning to Home

### Expected

Material bottom-navigation behaviour: Back on a non-start tab's root goes to Home (the start destination); only Back on Home leaves the app. A typed search query may be cleared first.

### Steps

- native1-05: Logged in, Home → Search → Rooms (or type 'the' in Search), press system Back once. Reopen the app from the launcher.
- native2-01: Log in (demo24), tap the Rooms tab, press system Back once.

### Evidence

![UI-179 evidence 1: 06-back-from-rooms.png](img/UI-179-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The shell does not intercept Back at a branch root.

- `apps/mobile/lib/app/app_shell.dart:24`

### Fix

Wrap the shell's Scaffold in PopScope(canPop: shell.currentIndex == 0, onPopInvokedWithResult: (didPop, _) { if (!didPop) shell.goBranch(0); }) (branch roots only; inner routes still pop normally). Optionally clear a non-empty Search query on the first Back. Add a widget test that simulates the system back (tester.binding.handlePopRoute()) on the Rooms tab and expects Home.

---

<a id="ui-185"></a>

## UI-185 · medium · With a badge showing, the bell and the Filters buttons are labelled only with the number ('2'), so TalkBack cannot tell them apart

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` (with akifdundar) · **Platform:** mobile · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** M-HOME-01, M-SEARCH-02, M-PROFILE-02, M-CHAT-01, M-NOTIF-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-02

### Observed

With unread notifications the bell's accessibility node has content-desc="2" and no 'Notifications' text (Home, Search, Profile, Rooms). With active filters the Filters button reads "1", "2" or "3". Without a badge Filters is labelled 'Filters'.

Code: BellButton (app_shell.dart:71-82) and the Filters IconButton (search_screen.dart:166-173) put a Badge with a Text label inside the icon; the Text becomes the node's label and the tooltip ('Notifications, 2 unread' / 'Filters') only the tooltip property. TalkBack's announcement itself was not recorded.

Seen by walkers:

- native2-02 (native; Pixel 7 Android 15): With a badge showing, the bell and the Filters icon buttons are announced only as a number ('2, button')

### Expected

The label keeps the purpose and adds the count: 'Notifications, 2 unread', 'Filters, 2 active' (M-HOME-01.bell-in-the-app-bar copy).

### Steps

- native2-02: Log in as demo23 (2 unread). Open Search, apply Drama and a director. uiautomator dump: nodes at [828,147][954,273] and [954,147][1080,273].

### Evidence

![UI-185 evidence 1: 110-filter-results.png](img/UI-185-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The badge text is merged into the button's semantics as its label.

- `apps/mobile/lib/app/app_shell.dart:72`
- `apps/mobile/lib/features/catalog/search_screen.dart:169`

### Fix

Wrap each IconButton in Semantics(label: 'Notifications, $unread unread' / 'Filters, ${n} active', button: true, excludeSemantics: true) (keep the tooltip for long-press). Add a semantics test (tester.getSemantics(find.byKey(...)).label).

Co-owners to involve: akifdundar.

---

<a id="ui-188"></a>

## UI-188 · low · In landscape, screen bodies ignore the display-cutout inset while the app bar and bottom nav respect it

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-02, M-CHAT-10, M-CHAT-01, M-HOME-01
- **Viewports:** Pixel 7 2400x1080 landscape (Android 15 emulator)
- **Sources:** walks native1-04

### Observed

The system reports a 136 px left inset (camera cutout side). App bar titles and the bottom nav start at 136–178 px, but bodies start at x = 32–42: the avatar, 'Add a line about your taste', the Rooms/Messages switch, Create/Join code/Discover and received chat bubbles sit in the cutout band (on a real Pixel 7 the camera hole covers them). On Rooms the list rows are inset but the controls above them are not.

Code: AppBar and NavigationBar apply MediaQuery padding themselves; the bodies' ListViews/Columns use fixed EdgeInsets without SafeArea (no orientation lock either, see UI-180).

Seen by walkers:

- native1-04 (native; Pixel 7 Android 15, landscape): In landscape, body content ignores the left display-cutout inset, while the app bar and bottom nav respect it

### Expected

Bodies honour horizontal safe-area insets, or phones are locked to portrait (the design draws phones in portrait only).

### Steps

- native1-04: Rotate a Pixel 7 to landscape; open My cinema, Rooms and a room.

### Evidence

![UI-188 evidence 1: 34-land-profile.png](img/UI-188-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No SafeArea(left/right) around screen bodies.

- `apps/mobile/lib/app/app_shell.dart:24`

### Fix

Lock phones to portrait (fix of UI-180). For tablets in landscape, wrap the AppShell body (and full-screen routes' bodies) in SafeArea(top: false, bottom: false) so left/right cutout insets apply everywhere.

---

<a id="ui-196"></a>

## UI-196 · low · Avatar initials and colours differ between screens for the same user ('D' and 'DE')

- **Area:** mobile-shell · **Owner:** `itu-itis23-ciftcia22` (with cigdemahmet27, tahacali, Ysk18) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-02, M-NOTIF-01, M-CHAT-09, M-PRIVACY-02, M-TWINS-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-09

### Observed

demo23 and demo24 show 'D' on the cinema header and Film twins rows, but 'DE' in Notifications, the private conversation header and Preview my cinema; colours differ too (red-tinted versus grey).

Code: at least four initials rules: twin_widgets.dart:15 (first letter of the username), profile_photo.dart:118 (first character), safety_parts.dart:30 initialsOf and chat_data.dart:39 initialsOf (two words → two letters, else the first two characters), each with its own CircleAvatar styling.

Seen by walkers:

- native2-09 (native; Pixel 7 Android 15): Avatar initials differ between screens for the same user ('D' and 'DE')

### Expected

One avatar (C-USER-CHIP) with one initials rule and one colour rule.

### Steps

- native2-09: Compare Profile, Film twins, Notifications, a conversation header and Privacy → Preview as Visitor for demo23/demo24.

### Evidence

![UI-196 evidence 1: 13-profile-demo23.png](img/UI-196-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Each area wrote its own avatar.

- `apps/mobile/lib/features/twins/twin_widgets.dart:15`
- `apps/mobile/lib/features/profile/profile_photo.dart:118`
- `apps/mobile/lib/features/safety/safety_parts.dart:30`
- `apps/mobile/lib/features/chat/chat_data.dart:39`

### Fix

Add one UserAvatar(user, size) in core/widgets (photo if any, else one initials rule from the design, colour from the tokens) and replace the four variants; a golden or unit test for the initials rule.

Co-owners to involve: cigdemahmet27, tahacali, Ysk18.

---
