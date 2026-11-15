# Copy

One source for the app, the web and the backend. A text that appears on mobile and web is identical; each row lists every screen ID it appears on (links open the frame). Placeholders: `{name}`. Dates and times: relative for recent ("5 min", "Yesterday"), absolute with the day name for events ("Fri 21:00", "12 Dec 2026"), always in the device's time zone.

Tone: short, calm, never blaming. Confirmations are questions; the confirm button repeats the verb. Destructive confirm buttons use the destructive style.

This file lists every error and refusal message (checked against every frame on 2026-11-15), confirmation, toast, notification and e-mail. Screen titles, labels and empty states that aren't messages are in the design files.

## Shared patterns (all screens)

| Screen                                                                                                                                                                                                                                                                                                     | Kind         | Text                                                                                                                                    |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------- |
| [M-SYSTEM-01](mobile/privacy-safety.dc.html#M-SYSTEM-01) [W-SYSTEM-01](web/shell.dc.html#W-SYSTEM-01)                                                                                                                                                                                                      | Not found    | **Nothing here** · This page doesn't exist, or it's no longer available. · Go back                                                      |
| [W-SYSTEM-02](web/shell.dc.html#W-SYSTEM-02)                                                                                                                                                                                                                                                               | Error        | **Couldn't load this.** Check your connection and try again. · Try again                                                                |
| [W-SYSTEM-03](web/shell.dc.html#W-SYSTEM-03) [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10)                                                                                                                                                                                                                    | Banner       | You're offline. Showing saved content.                                                                                                  |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)                                                                                                                                                                                                                         | Banner       | Reconnecting… → Back online, {n} new messages                                                                                           |
| [W-SYSTEM-04](web/shell.dc.html#W-SYSTEM-04)                                                                                                                                                                                                                                                               | Gate         | **Use a computer** · The admin panel opens on a computer. · Below 1024 px: Make the window wider to use the admin panel.                |
| [M-PROFILE-04](mobile/cinema.dc.html#M-PROFILE-04) [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05) [M-DIARY-02](mobile/diary.dc.html#M-DIARY-02) [W-DIARY-02](web/diary-stats.dc.html#W-DIARY-02)                                                                                                          | Refusal      | This {field} can't be saved yet: {reason}. Your text is still here, so you can edit it.                                                 |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07) [W-EVENT-01](web/night-events.dc.html#W-EVENT-01) [M-EVENT-01](mobile/night-events.dc.html#M-EVENT-01) [W-VERIFIED-02](web/twins-verified.dc.html#W-VERIFIED-02) [M-VERIFIED-03](mobile/verified.dc.html#M-VERIFIED-03) | Refusal      | Use a secure https:// link · This site is blocked                                                                                       |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02)                                                                                                                                                                                                                | Rate limit   | Button: Try again in {m:ss}                                                                                                             |
| [M-PROFILE-04](mobile/cinema.dc.html#M-PROFILE-04) [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05)                                                                                                                                                                                                         | Confirmation | **Leave without saving?** Your changes will be lost. · Keep editing / Leave                                                             |
| [W-SEARCH-02](web/discovery.dc.html#W-SEARCH-02) [W-FILM-01](web/discovery.dc.html#W-FILM-01)                                                                                                                                                                                                              | Prompt       | **Log in to {rate / log / save films}** · Create a free account to log films, rate them and keep a watchlist. · Log in / Create account |
| [M-DIARY-01](mobile/diary.dc.html#M-DIARY-01) [W-DIARY-01](web/diary-stats.dc.html#W-DIARY-01) [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05)                                                                                                                                                             | Error        | Couldn't save. Your changes are still here. · Try again                                                                                 |
| [W-SYSTEM-03](web/shell.dc.html#W-SYSTEM-03)                                                                                                                                                                                                                                                               | Banner       | (subtitle) Showing saved content where we can. We will reconnect automatically.                                                         |

## AUTH

| Screen                                                                                      | Kind   | Text                                                                                                                                                                                    |
| ------------------------------------------------------------------------------------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Error  | E-mail or password is incorrect.                                                                                                                                                        |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Error  | **Verify your e-mail first** · We sent a link to {email}. · Resend link                                                                                                                 |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Error  | **Too many attempts** · For your security, logging in is paused for a moment. · Try again in {m:ss}                                                                                     |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04)                                                  | Error  | **No connection** · We couldn't reach Solaris. Check your network and try again.                                                                                                        |
| [M-AUTH-04](mobile/auth.dc.html#M-AUTH-04) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Info   | **You've been logged out** · Your session ended, or you logged out on another device. Log in again to continue.                                                                         |
| [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02)                                            | Info   | You were logged out in another tab.                                                                                                                                                     |
| [M-AUTH-01](mobile/auth.dc.html#M-AUTH-01) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Error  | Google sign-in was cancelled. · Couldn't sign in with Google. Try again, or use your e-mail.                                                                                            |
| [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02)                                            | Error  | Passkey sign-in was cancelled. · This passkey isn't linked to an account here.                                                                                                          |
| [M-AUTH-02](mobile/auth.dc.html#M-AUTH-02) [W-AUTH-03](web/auth-settings.dc.html#W-AUTH-03) | Error  | Enter an e-mail like name@example.com · That username is taken. · Use 3–30 lowercase letters, numbers or _. · Use at least 10 characters. · {estimator warning}. {estimator suggestion} |
| [M-AUTH-03](mobile/auth.dc.html#M-AUTH-03) [W-AUTH-04](web/auth-settings.dc.html#W-AUTH-04) | Screen | **Check your inbox** · We sent a link to {email}. It works for 24 hours. If you don't verify within 7 days, the account is removed. · Open mail app · Resend link (Resend in {m:ss})    |
| [M-AUTH-07](mobile/auth.dc.html#M-AUTH-07) [W-AUTH-05](web/auth-settings.dc.html#W-AUTH-05) | Screen | **Check your inbox** · If there's an account for {email}, we sent a link. It works for 30 minutes and opens in your browser.                                                            |
| [W-AUTH-07](web/shell.dc.html#W-AUTH-07)                                                    | Error  | This link has expired or was already used. · Send a new link                                                                                                                            |
| [W-AUTH-08](web/shell.dc.html#W-AUTH-08)                                                    | Error  | This link has expired. Ask for a new one. · Toast: Password changed. Other devices were logged out.                                                                                     |
| [M-AUTH-08](mobile/auth.dc.html#M-AUTH-08) [W-AUTH-09](web/auth-settings.dc.html#W-AUTH-09) | Screen | **Your account is suspended** · Until {date} / Until it's lifted. · Reason: {reason} · Log out                                                                                          |
| [M-AUTH-03](mobile/auth.dc.html#M-AUTH-03) [W-AUTH-04](web/auth-settings.dc.html#W-AUTH-04) | Info   | We sent you a link. Open it to verify your e-mail and activate your account. · Can't find it? Check spam or promotions.                                                                 |
| [M-AUTH-03](mobile/auth.dc.html#M-AUTH-03) [W-AUTH-04](web/auth-settings.dc.html#W-AUTH-04) | Info   | (reset) If there's an account for this e-mail, we've sent a link to reset your password.                                                                                                |
| [M-AUTH-01](mobile/auth.dc.html#M-AUTH-01) [W-AUTH-02](web/auth-settings.dc.html#W-AUTH-02) | Error  | (Google failed) Something went wrong on the way. Try again, or use your e-mail.                                                                                                         |
| [W-AUTH-08](web/shell.dc.html#W-AUTH-08)                                                    | Help   | At least 10 characters. After saving, other devices are logged out.                                                                                                                     |

## ACCOUNT / SETTINGS

| Screen                                                                                                       | Kind         | Text                                                                                                                    |
| ------------------------------------------------------------------------------------------------------------ | ------------ | ----------------------------------------------------------------------------------------------------------------------- |
| [M-ACCOUNT-03](mobile/auth.dc.html#M-ACCOUNT-03) [W-ACCOUNT-02](web/auth-settings.dc.html#W-ACCOUNT-02)      | Toast        | Password changed. Other devices were logged out.                                                                        |
| [M-ACCOUNT-03](mobile/auth.dc.html#M-ACCOUNT-03) [W-ACCOUNT-02](web/auth-settings.dc.html#W-ACCOUNT-02)      | Error        | Your current password is incorrect.                                                                                     |
| [M-ACCOUNT-02](mobile/auth.dc.html#M-ACCOUNT-02)                                                             | Error        | That username is taken.                                                                                                 |
| [M-ACCOUNT-04](mobile/auth.dc.html#M-ACCOUNT-04) [W-ACCOUNT-01](web/auth-settings.dc.html#W-ACCOUNT-01)      | Info         | We'll e-mail you a link to set a password.                                                                              |
| [M-ACCOUNT-01](mobile/auth.dc.html#M-ACCOUNT-01) [W-ACCOUNT-01](web/auth-settings.dc.html#W-ACCOUNT-01)      | Disabled     | Disconnect Google: Set a password first, so you can still log in.                                                       |
| [M-ACCOUNT-01](mobile/auth.dc.html#M-ACCOUNT-01) [W-ACCOUNT-01](web/auth-settings.dc.html#W-ACCOUNT-01)      | Confirmation | **Log out of all devices?** You'll need to log in again everywhere, including here. · Cancel / Log out everywhere       |
| [W-ACCOUNT-03](web/auth-settings.dc.html#W-ACCOUNT-03)                                                       | Confirmation | **Remove this passkey?** You won't be able to sign in with it on {device}. · Cancel / Remove passkey                    |
| [M-SETTINGS-01](mobile/notifications.dc.html#M-SETTINGS-01)                                                  | Confirmation | **Log out?** · Cancel / Log out                                                                                         |
| [M-SETTINGS-02](mobile/discovery.dc.html#M-SETTINGS-02) [W-SETTINGS-01](web/discovery.dc.html#W-SETTINGS-01) | Info         | Your country decides what "Where to watch" shows on every film page. · Guest: Turkey · Log in to change · Toast: Saved. |
| [M-ACCOUNT-01](mobile/auth.dc.html#M-ACCOUNT-01)                                                             | Confirmation | You'll be logged out everywhere, including this phone. Log back in with your password or Google.                        |
| [W-ACCOUNT-01](web/auth-settings.dc.html#W-ACCOUNT-01)                                                       | Confirmation | You'll be logged out everywhere, including this browser. Log back in with your password, a passkey or Google.           |

## PRIVACY / SAFETY

| Screen                                                                                                            | Kind         | Text                                                                                                                                                                                                                                    |
| ----------------------------------------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [M-PRIVACY-01](mobile/privacy-safety.dc.html#M-PRIVACY-01) [W-PRIVACY-01](web/auth-settings.dc.html#W-PRIVACY-01) | Info         | Sections: Diary (entries, watched shelves and individual ratings) · Reviews · Lists · Watchlist · Statistics. Your ratings still help us find your film twins, but nobody else can see them.                                            |
| [M-PRIVACY-01](mobile/privacy-safety.dc.html#M-PRIVACY-01) [W-PRIVACY-01](web/auth-settings.dc.html#W-PRIVACY-01) | Toast        | Saved · Error: Couldn't save. Your previous levels are kept. · Try again                                                                                                                                                                |
| [M-PRIVACY-01](mobile/privacy-safety.dc.html#M-PRIVACY-01) [W-PRIVACY-01](web/auth-settings.dc.html#W-PRIVACY-01) | Info         | Limited by profile: {level}                                                                                                                                                                                                             |
| [M-SAFETY-01](mobile/privacy-safety.dc.html#M-SAFETY-01) [W-SAFETY-02](web/auth-settings.dc.html#W-SAFETY-02)     | Confirmation | **Block @{username}?** They won't see your cinema or messages, and you won't see theirs. They won't be told. You can unblock them later in Settings → Blocked users. · Cancel / Block                                                   |
| [M-SAFETY-01](mobile/privacy-safety.dc.html#M-SAFETY-01) [W-SAFETY-02](web/auth-settings.dc.html#W-SAFETY-02)     | Toast        | @{username} is blocked.                                                                                                                                                                                                                 |
| [M-SAFETY-03](mobile/privacy-safety.dc.html#M-SAFETY-03) [W-SAFETY-01](web/auth-settings.dc.html#W-SAFETY-01)     | Confirmation | **Unblock @{username}?** Earlier matches, conversations and invitations won't come back. · Cancel / Unblock                                                                                                                             |
| [M-SAFETY-03](mobile/privacy-safety.dc.html#M-SAFETY-03) [W-SAFETY-01](web/auth-settings.dc.html#W-SAFETY-01)     | Toast        | @{username} is unblocked.                                                                                                                                                                                                               |
| [M-SAFETY-02](mobile/privacy-safety.dc.html#M-SAFETY-02) [W-SAFETY-03](web/auth-settings.dc.html#W-SAFETY-03)     | Sheet        | Titles: Report @{username} · Report review · Report list · Report message · Report room · Report Movie Night · Report Film Event. Reasons: Spam · Harassment · Hate speech · Sexual content · Spoiler · Other. Comment (optional, 500). |
| [M-SAFETY-02](mobile/privacy-safety.dc.html#M-SAFETY-02) [W-SAFETY-03](web/auth-settings.dc.html#W-SAFETY-03)     | Error        | Choose a reason to send. · This content is no longer available. · Couldn't send. Try again.                                                                                                                                             |
| [M-SAFETY-02](mobile/privacy-safety.dc.html#M-SAFETY-02) [W-SAFETY-03](web/auth-settings.dc.html#W-SAFETY-03)     | Confirmation | **Thanks for reporting** · Moderators will review it. They won't know it was you. · Also block @{username} · Done                                                                                                                       |
| [M-PRIVACY-01](mobile/privacy-safety.dc.html#M-PRIVACY-01) [W-PRIVACY-01](web/auth-settings.dc.html#W-PRIVACY-01) | Toast        | Privacy settings saved                                                                                                                                                                                                                  |
| [M-PRIVACY-01](mobile/privacy-safety.dc.html#M-PRIVACY-01) [W-PRIVACY-01](web/auth-settings.dc.html#W-PRIVACY-01) | Help         | (matches only) Only your film twins can see your cinema. Everyone else gets "not found". · (private) Only you can see your cinema. Everyone else gets "not found".                                                                      |
| [M-SAFETY-01](mobile/privacy-safety.dc.html#M-SAFETY-01) [W-SAFETY-02](web/auth-settings.dc.html#W-SAFETY-02)     | Toast        | @{username} is blocked                                                                                                                                                                                                                  |
| [W-SAFETY-02](web/auth-settings.dc.html#W-SAFETY-02)                                                              | Confirmation | (from a conversation) They won't see your cinema or messages, and you won't see theirs. They won't be told. This conversation will be removed for both of you.                                                                          |
| [M-SAFETY-03](mobile/privacy-safety.dc.html#M-SAFETY-03) [W-SAFETY-01](web/auth-settings.dc.html#W-SAFETY-01)     | Confirmation | They'll be able to find your cinema and contact you again, as your privacy settings allow. Earlier matches, conversations and invitations won't come back.                                                                              |
| [M-SAFETY-03](mobile/privacy-safety.dc.html#M-SAFETY-03) [W-SAFETY-01](web/auth-settings.dc.html#W-SAFETY-01)     | Toast        | @{username} is unblocked                                                                                                                                                                                                                |
| [M-SAFETY-02](mobile/privacy-safety.dc.html#M-SAFETY-02) [W-SAFETY-03](web/auth-settings.dc.html#W-SAFETY-03)     | Error        | (content gone) It may have been removed already, so there's nothing left to report.                                                                                                                                                     |

## VERIFIED

| Screen                                                                                                           | Kind              | Text                                                                                                                     |
| ---------------------------------------------------------------------------------------------------------------- | ----------------- | ------------------------------------------------------------------------------------------------------------------------ |
| [M-VERIFIED-03](mobile/verified.dc.html#M-VERIFIED-03) [W-VERIFIED-02](web/twins-verified.dc.html#W-VERIFIED-02) | Status above form | NOT APPROVED · {date} · Not approved this time · {reason}                                                                |
| [M-VERIFIED-03](mobile/verified.dc.html#M-VERIFIED-03) [W-VERIFIED-02](web/twins-verified.dc.html#W-VERIFIED-02) | Error             | Tell us a little about the account. This field is required. · Enter a full web address, like https://example.com         |
| [M-VERIFIED-03](mobile/verified.dc.html#M-VERIFIED-03)                                                           | Error             | **Couldn't send your application** · Your answers are kept. Check your connection and try again.                         |
| [M-VERIFIED-04](mobile/verified.dc.html#M-VERIFIED-04) [W-VERIFIED-03](web/twins-verified.dc.html#W-VERIFIED-03) | Status            | Application sent · You're verified · Not approved this time · Your blue tick was removed                                 |
| [M-CHAT-04](mobile/verified.dc.html#M-CHAT-04) [W-CHAT-01](web/twins-verified.dc.html#W-CHAT-01)                 | Disabled          | Only verified accounts can create public rooms. Get verified →                                                           |
| [M-VERIFIED-04](mobile/verified.dc.html#M-VERIFIED-04) [W-VERIFIED-03](web/twins-verified.dc.html#W-VERIFIED-03) | Status            | (not approved) Thanks for applying. The team couldn't confirm the account from what was sent.                            |
| [M-VERIFIED-04](mobile/verified.dc.html#M-VERIFIED-04) [W-VERIFIED-03](web/twins-verified.dc.html#W-VERIFIED-03) | Status            | (tick removed) Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before. |
| [M-VERIFIED-02](mobile/verified.dc.html#M-VERIFIED-02) [W-VERIFIED-01](web/twins-verified.dc.html#W-VERIFIED-01) | Info              | It isn't for personal or fan accounts                                                                                    |

## SEARCH / FILM / SOON

| Screen                                                                                               | Kind  | Text                                                                                                                              |
| ---------------------------------------------------------------------------------------------------- | ----- | --------------------------------------------------------------------------------------------------------------------------------- |
| [M-SEARCH-02](mobile/discovery.dc.html#M-SEARCH-02) [W-SEARCH-02](web/discovery.dc.html#W-SEARCH-02) | Empty | **Nothing for "{q}"** · Check the spelling, or search for a director or actor. · With filters: **No films match** · Clear filters |
| [M-SEARCH-02](mobile/discovery.dc.html#M-SEARCH-02) [W-SEARCH-02](web/discovery.dc.html#W-SEARCH-02) | Error | **Couldn't load results** · Check your connection and try again. · Try again                                                      |
| [M-SOON-01](mobile/discovery.dc.html#M-SOON-01) [W-SOON-01](web/discovery.dc.html#W-SOON-01)         | Empty | **No {genre} coming soon** · Nothing in this genre is announced yet. · End: That's everything announced so far.                   |
| [M-SOON-01](mobile/discovery.dc.html#M-SOON-01) [W-SOON-01](web/discovery.dc.html#W-SOON-01)         | Toast | Added to your watchlist. We'll remind you on release day. · Undo                                                                  |
| [M-FILM-01](mobile/discovery.dc.html#M-FILM-01) [W-FILM-01](web/discovery.dc.html#W-FILM-01)         | Info  | Releases in Turkey on {Fri 12 Dec 2026}                                                                                           |

## DIARY / LISTS / PROFILE

| Screen                                                                                             | Kind           | Text                                                                                                                                          |
| -------------------------------------------------------------------------------------------------- | -------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| [M-DIARY-03](mobile/diary.dc.html#M-DIARY-03) [W-DIARY-03](web/diary-stats.dc.html#W-DIARY-03)     | Label          | Rating in this log · Your current rating for this film                                                                                        |
| [M-FILM-01](mobile/discovery.dc.html#M-FILM-01) [W-FILM-01](web/discovery.dc.html#W-FILM-01)       | Info           | App: The rating above is your current one. Web: Your current rating: {stars}. Both end: Each diary entry keeps the rating you gave that time. |
| [M-PROFILE-02](mobile/cinema.dc.html#M-PROFILE-02) [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05) | Empty          | **Add films you want to watch** · Coming soon label: Coming soon · {date} / Coming soon · {date} · Worldwide date                             |
| [M-DIARY-01](mobile/diary.dc.html#M-DIARY-01) [W-DIARY-01](web/diary-stats.dc.html#W-DIARY-01)     | Toast          | Logged. Removed from your watchlist. · View in diary                                                                                          |
| [M-DIARY-01](mobile/diary.dc.html#M-DIARY-01) [W-DIARY-01](web/diary-stats.dc.html#W-DIARY-01)     | Error          | Couldn't save. Your log is still here. · Try again                                                                                            |
| [M-DIARY-02](mobile/diary.dc.html#M-DIARY-02) [W-DIARY-02](web/diary-stats.dc.html#W-DIARY-02)     | Refusal        | This review can't be saved yet: {reason}. Your text is still here.                                                                            |
| [M-DIARY-02](mobile/diary.dc.html#M-DIARY-02)                                                      | Confirmation   | **Discard this review?** · Keep writing / Discard                                                                                             |
| [M-DIARY-04](mobile/diary.dc.html#M-DIARY-04) [W-DIARY-03](web/diary-stats.dc.html#W-DIARY-03)     | Confirmation   | **Delete this entry?** Your rating and review for this film stay. · Cancel / Delete                                                           |
| [M-DIARY-04](mobile/diary.dc.html#M-DIARY-04) [W-DIARY-03](web/diary-stats.dc.html#W-DIARY-03)     | Toast          | Entry deleted · Undo                                                                                                                          |
| [M-DIARY-05](mobile/diary.dc.html#M-DIARY-05) [W-DIARY-04](web/diary-stats.dc.html#W-DIARY-04)     | Toast          | Removed from your watchlist · Undo                                                                                                            |
| [M-PROFILE-03](mobile/cinema.dc.html#M-PROFILE-03) [W-PROFILE-02](web/cinema.dc.html#W-PROFILE-02) | Error          | This photo is over 5 MB. Choose a smaller one. · Use a JPEG, PNG or WebP image. · Couldn't upload your photo. Try again.                      |
| [M-PROFILE-02](mobile/cinema.dc.html#M-PROFILE-02) [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05) | Toast          | Your lobby is saved                                                                                                                           |
| [M-PROFILE-05](mobile/cinema.dc.html#M-PROFILE-05) [W-PROFILE-03](web/cinema.dc.html#W-PROFILE-03) | Info           | Your four are full. Pick a frame to swap for {film}.                                                                                          |
| [M-LISTS-03](mobile/cinema.dc.html#M-LISTS-03) [W-LISTS-04](web/cinema.dc.html#W-LISTS-04)         | Confirmation   | **Delete this list?** "{title}" and its order will be gone. The films stay in your diary and watchlist. · Cancel / Delete list                |
| [M-LISTS-01](mobile/cinema.dc.html#M-LISTS-01) [W-LISTS-01](web/cinema.dc.html#W-LISTS-01)         | Toast          | Added to {list} · Removed from {list}                                                                                                         |
| [M-LISTS-04](mobile/cinema.dc.html#M-LISTS-04) [W-LISTS-03](web/cinema.dc.html#W-LISTS-03)         | Toast          | Added to your watchlist · Undo                                                                                                                |
| [M-DIARY-01](mobile/diary.dc.html#M-DIARY-01)                                                      | Error          | Couldn't save. Your rating and date are still here.                                                                                           |
| [M-DIARY-02](mobile/diary.dc.html#M-DIARY-02)                                                      | Toast          | Rating removed. Your review stays.                                                                                                            |
| [M-DIARY-02](mobile/diary.dc.html#M-DIARY-02) [W-DIARY-02](web/diary-stats.dc.html#W-DIARY-02)     | Refusal reason | It contains a link to a blocked site.                                                                                                         |
| [M-DIARY-04](mobile/diary.dc.html#M-DIARY-04) [W-DIARY-03](web/diary-stats.dc.html#W-DIARY-03)     | Confirmation   | {film}, watched {date}, and its review will be removed from your diary. Your rating for the film stays.                                       |
| [M-PROFILE-03](mobile/cinema.dc.html#M-PROFILE-03)                                                 | Error          | Your cropped photo is kept. Check your connection and try again.                                                                              |
| [M-PROFILE-02](mobile/privacy-safety.dc.html#M-PROFILE-02)                                         | Toast          | Photo removed                                                                                                                                 |
| [M-PROFILE-04](mobile/cinema.dc.html#M-PROFILE-04)                                                 | Confirmation   | You changed your {fields}. Leave without saving?                                                                                              |
| [W-PROFILE-05](web/cinema.dc.html#W-PROFILE-05)                                                    | Confirmation   | Your changes to the lobby will be lost.                                                                                                       |
| [M-LISTS-03](mobile/cinema.dc.html#M-LISTS-03) [W-LISTS-04](web/cinema.dc.html#W-LISTS-04)         | Confirmation   | "{list}" and its order will be gone. The films stay in your diary and watchlist.                                                              |
| [W-STATS-01](web/diary-stats.dc.html#W-STATS-01)                                                   | Error          | Couldn't load your year                                                                                                                       |
| [W-STATS-01](web/diary-stats.dc.html#W-STATS-01)                                                   | Toast          | Link copied. Your matches can open it. (the audience follows the Statistics privacy level)                                                    |

## TWINS

| Screen                                                                                                  | Kind         | Text                                                                                                                                      |
| ------------------------------------------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| [M-TWINS-02](web/twins-verified.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02) | Confirmation | **Decline {name}'s request?** {name} won't be told. You can still send them a request later. · Decline / Keep request                     |
| [M-TWINS-02](web/twins-verified.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02) | Confirmation | **Withdraw your request?** {name} won't be told. You can send a new request any time. · Withdraw / Keep request                           |
| [M-TWINS-02](web/twins-verified.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02) | Screen       | **You're matched with {name}** · You can message each other now, and you'll see what {name} shares with matches. · Message / Visit cinema |
| [M-TWINS-02](web/twins-verified.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02) | Info         | Rate {n} more films to find your film twins                                                                                               |
| [M-TWINS-02](mobile/cinema.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02)      | Confirmation | Decline {name}'s request? · {name} won't be told. You can still send them a request later.                                                |
| [M-TWINS-02](mobile/cinema.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02)      | Confirmation | (withdraw) {name} won't be told. You can send a new request any time.                                                                     |
| [M-TWINS-02](mobile/cinema.dc.html#M-TWINS-02) [W-TWINS-02](web/twins-verified.dc.html#W-TWINS-02)      | Empty        | When someone sends you a match request, it shows up here.                                                                                 |

## CHAT

| Screen                                                                                           | Kind         | Text                                                                                                     |
| ------------------------------------------------------------------------------------------------ | ------------ | -------------------------------------------------------------------------------------------------------- |
| [M-CHAT-03](mobile/chat.dc.html#M-CHAT-03) [W-CHAT-02](web/chat.dc.html#W-CHAT-02)               | Error        | This room is full (100 / 100).                                                                           |
| [M-CHAT-06](mobile/chat.dc.html#M-CHAT-06) [W-CHAT-03](web/chat.dc.html#W-CHAT-03)               | Error        | Invalid invite code. Check it with the person who sent it.                                               |
| [M-CHAT-04](mobile/verified.dc.html#M-CHAT-04) [W-CHAT-01](web/twins-verified.dc.html#W-CHAT-01) | Refusal      | This name can't be used: {reason}.                                                                       |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)               | Refusal      | Messages can be up to 2,000 characters. · This message can't be sent: {reason}. Your text is still here. |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)               | State        | Sending… · Not sent. Retry · Message deleted                                                             |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)               | Confirmation | **Delete this message?** Everyone will see "Message deleted". · Cancel / Delete                          |
| [M-CHAT-08](mobile/chat.dc.html#M-CHAT-08) [W-CHAT-05](web/chat.dc.html#W-CHAT-05)               | Confirmation | **Remove {name} from {room}?** They can't rejoin until a moderator allows it. · Cancel / Remove          |
| [M-CHAT-07](mobile/chat.dc.html#M-CHAT-07) [W-CHAT-05](web/chat.dc.html#W-CHAT-05)               | Confirmation | **Leave {room}?** {name} becomes the owner. · Last member: The room will be closed.                      |
| [M-CHAT-05](mobile/chat.dc.html#M-CHAT-05) [W-CHAT-04](web/chat.dc.html#W-CHAT-04)               | Confirmation | **Revoke this code?** People who haven't joined yet can't use it. · Cancel / Revoke                      |
| [M-CHAT-05](mobile/chat.dc.html#M-CHAT-05) [W-CHAT-04](web/chat.dc.html#W-CHAT-04)               | Toast        | Code copied                                                                                              |
| [M-CHAT-10](mobile/chat.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)               | Info         | You were removed from this room. You can't send messages here any more.                                  |
| [M-CHAT-03](mobile/chat.dc.html#M-CHAT-03) [W-CHAT-08](web/chat.dc.html#W-CHAT-08)               | Toast        | You joined the room                                                                                      |
| [M-CHAT-08](mobile/verified.dc.html#M-CHAT-08) [W-CHAT-05](web/chat.dc.html#W-CHAT-05)           | Confirmation | {name} won't be able to rejoin, even with a code, until you allow it. They aren't told who removed them. |
| [M-CHAT-10](mobile/privacy-safety.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)     | Confirmation | (delete message) Everyone in the room will see "Message deleted".                                        |
| [M-CHAT-10](mobile/privacy-safety.dc.html#M-CHAT-10)                                             | Banner       | You're offline. New messages will load when you're back.                                                 |
| [M-CHAT-10](mobile/privacy-safety.dc.html#M-CHAT-10) [W-CHAT-07](web/chat.dc.html#W-CHAT-07)     | Refusal      | This message can't be sent: {reason}. Edit it and try again.                                             |
| [W-CHAT-04](web/chat.dc.html#W-CHAT-04)                                                          | Confirmation | {code} will stop working at once. People already in the room stay.                                       |
| [W-CHAT-05](web/chat.dc.html#W-CHAT-05)                                                          | Confirmation | (owner leaving) {name} will become the owner, as the longest-standing room moderator.                    |
| [W-CHAT-07](web/chat.dc.html#W-CHAT-07)                                                          | Info         | You were removed from this room. It will disappear from your list when you leave this page.              |
| [W-CHAT-07](web/chat.dc.html#W-CHAT-07)                                                          | Empty        | **Nothing here yet** · You can message people once you're matched. Find your film twins to start.        |

## NIGHT / EVENT

| Screen                                                                                                                                                                                                        | Kind               | Text                                                                                                     |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | -------------------------------------------------------------------------------------------------------- |
| [M-NIGHT-02](mobile/night-events.dc.html#M-NIGHT-02) [W-NIGHT-03](web/night-events.dc.html#W-NIGHT-03) [M-EVENT-01](mobile/night-events.dc.html#M-EVENT-01) [W-EVENT-01](web/night-events.dc.html#W-EVENT-01) | Help               | Your time zone: {Europe/Istanbul} (under every date and time field)                                      |
| [M-NIGHT-02](mobile/night-events.dc.html#M-NIGHT-02) [W-NIGHT-03](web/night-events.dc.html#W-NIGHT-03)                                                                                                        | Error              | Voting has to close before the night starts. · Pick a time in the future.                                |
| [M-EVENT-01](mobile/night-events.dc.html#M-EVENT-01) [W-EVENT-01](web/night-events.dc.html#W-EVENT-01)                                                                                                        | Error              | Use a secure https:// link · This site is blocked                                                        |
| [M-NIGHT-08](mobile/night-events.dc.html#M-NIGHT-08) [W-NIGHT-01](web/night-events.dc.html#W-NIGHT-01)                                                                                                        | Disabled           | Voting has closed.                                                                                       |
| [M-EVENT-03](mobile/night-events.dc.html#M-EVENT-03) [W-NIGHT-01](web/night-events.dc.html#W-NIGHT-01)                                                                                                        | Disabled           | This event has started.                                                                                  |
| [M-NIGHT-03](mobile/night-events.dc.html#M-NIGHT-03) [W-NIGHT-04](web/night-events.dc.html#W-NIGHT-04)                                                                                                        | Error              | The list is full (10 films). · Already a candidate.                                                      |
| [M-NIGHT-05](mobile/night-events.dc.html#M-NIGHT-05) [W-NIGHT-05](web/night-events.dc.html#W-NIGHT-05)                                                                                                        | Info               | Nobody said yes. {creator} picks the film.                                                               |
| [M-NIGHT-03](mobile/night-events.dc.html#M-NIGHT-03) [W-NIGHT-04](web/night-events.dc.html#W-NIGHT-04)                                                                                                        | Confirmation       | **Cancel this Movie Night?** Participants will be told. · Keep it / Cancel night                         |
| [M-EVENT-02](mobile/night-events.dc.html#M-EVENT-02) [W-EVENT-02](web/night-events.dc.html#W-EVENT-02)                                                                                                        | Confirmation       | **Cancel this event?** Participants will be told, and ticket cards are removed. · Keep it / Cancel event |
| [M-NIGHT-03](mobile/night-events.dc.html#M-NIGHT-03) [W-NIGHT-04](web/night-events.dc.html#W-NIGHT-04)                                                                                                        | Confirmation       | Last participant leaving: **Leave this Movie Night?** You're the last one, so it will be cancelled.      |
| [M-NIGHT-08](mobile/night-events.dc.html#M-NIGHT-08) [W-NIGHT-01](web/night-events.dc.html#W-NIGHT-01) [M-EVENT-03](mobile/night-events.dc.html#M-EVENT-03) [W-EVENT-02](web/night-events.dc.html#W-EVENT-02) | Info (live update) | Time changed · Venue changed · Cancelled by {name}                                                       |
| [M-NIGHT-03](mobile/night-events.dc.html#M-NIGHT-03) [W-NIGHT-04](web/night-events.dc.html#W-NIGHT-04)                                                                                                        | Info               | The list is full (10 films). Votes decide from here.                                                     |
| [M-NIGHT-03](mobile/night-events.dc.html#M-NIGHT-03)                                                                                                                                                          | Confirmation       | You're the last participant, so the Movie Night will be cancelled.                                       |
| [M-NIGHT-02](mobile/night-events.dc.html#M-NIGHT-02)                                                                                                                                                          | Help               | (deadline) Set to {n} hours before the start. It must be before the start.                               |
| [M-EVENT-02](mobile/privacy-safety.dc.html#M-EVENT-02) [W-EVENT-02](web/night-events.dc.html#W-EVENT-02)                                                                                                      | Live update        | Time changed to {time} · Venue changed just now.                                                         |
| [W-EVENT-02](web/night-events.dc.html#W-EVENT-02)                                                                                                                                                             | Live update        | **This event was cancelled.** · {name} cancelled it. Your ticket card was removed from Home.             |

## NOTIFICATIONS

| Screen                                                                                                        | Kind         | Text                                                                                                                                                                 |
| ------------------------------------------------------------------------------------------------------------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Row          | Match request from {name} · {name} accepted your match request · {n} new messages from {name} · You're now a room moderator in {room} · You were removed from {room} |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Row          | New Movie Night in {room} · Voting closes in 1 hour · {film} won the vote · Starting now: {film} · Time changed: {title} · Cancelled: {title}                        |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Row          | Tomorrow: {film} at {venue} · Changed: {event} · Cancelled: {event} · Today in cinemas: {film}                                                                       |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Row          | Your {content} was removed because it broke the community rules. · Your report was reviewed. Thanks for helping keep Solaris kind.                                   |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Row          | Your application was approved · Your application was not approved · Your blue tick was removed                                                                       |
| [M-NOTIF-01](mobile/verified.dc.html#M-NOTIF-01) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02)      | Empty        | **You're all caught up**                                                                                                                                             |
| [M-NOTIF-02](mobile/notifications.dc.html#M-NOTIF-02) [W-NOTIF-02](web/home-notifications.dc.html#W-NOTIF-02) | Banner/toast | Shows the row text; tap opens the target.                                                                                                                            |

## ADMIN / MOD (web)

| Screen                                                                                | Kind         | Text                                                                                                                                                                                                                                                                                   |
| ------------------------------------------------------------------------------------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [W-ADMIN-01](web/admin.dc.html#W-ADMIN-01)                                            | Error        | Statistics couldn't be loaded. Nothing has changed. Try again in a moment. · Reload                                                                                                                                                                                                    |
| [W-ADMIN-03](web/admin.dc.html#W-ADMIN-03)                                            | Disabled     | You can't change your own role. · You can't suspend yourself.                                                                                                                                                                                                                          |
| [W-ADMIN-04](web/admin.dc.html#W-ADMIN-04)                                            | Confirmation | **Change role for @{username}** · The new role applies from their next request. · Make {role}                                                                                                                                                                                          |
| [W-ADMIN-05](web/admin.dc.html#W-ADMIN-05)                                            | Confirmation | **Suspend @{username}?** · What happens: Their next request is refused, and they see the suspended screen with your reason. Their open connections close. Their profile, reviews and messages are hidden from everyone except staff. It ends by itself at the end date. · Suspend user |
| [W-ADMIN-05](web/admin.dc.html#W-ADMIN-05)                                            | Error        | Add a reason. The user sees it on the suspended screen. · The suspension wasn't saved. Nothing has changed. Try again.                                                                                                                                                                 |
| [W-ADMIN-06](web/admin.dc.html#W-ADMIN-06)                                            | Confirmation | **Lift the suspension for @{username}?** They can use Solaris again from their next request. · Lift suspension                                                                                                                                                                         |
| [W-ADMIN-07](web/admin.dc.html#W-ADMIN-07)                                            | Confirmation | **Revoke the blue tick for @{username}?** The tick disappears everywhere, and they can no longer create public rooms. · Revoke blue tick                                                                                                                                               |
| [W-ADMIN-08](web/admin.dc.html#W-ADMIN-08)                                            | Info         | Already decided by another admin · {name} approved this application at {time}. Nothing was changed by you.                                                                                                                                                                             |
| [W-ADMIN-08](web/admin.dc.html#W-ADMIN-08) [W-ADMIN-03](web/admin.dc.html#W-ADMIN-03) | Toast        | Application approved · @{username} is suspended until {date}. · @{username} is now a {role}. · Undo                                                                                                                                                                                    |
| [W-MOD-02](web/moderation.dc.html#W-MOD-02)                                           | Confirmation | **Remove this {content}?** It is hidden from everyone except staff. The author is told it broke the community rules, with your reason. · Remove {content} / Remove and cancel night / Remove and cancel event                                                                          |
| [W-MOD-02](web/moderation.dc.html#W-MOD-02)                                           | Error        | Choose a reason. The author sees it.                                                                                                                                                                                                                                                   |
| [W-MOD-03](web/moderation.dc.html#W-MOD-03)                                           | Disabled     | Moderators and Admins can't be suspended from the queue. Ask an Admin.                                                                                                                                                                                                                 |
| [W-MOD-01](web/moderation.dc.html#W-MOD-01)                                           | Info         | Already closed by another moderator · {name} removed this {content} at {time}. Nothing was changed by you.                                                                                                                                                                             |
| [W-MOD-01](web/moderation.dc.html#W-MOD-01)                                           | Toast        | {Content} removed. The author and {n} reporters were told. · View history                                                                                                                                                                                                              |
| [W-MOD-06](web/moderation.dc.html#W-MOD-06)                                           | Error        | "{word}" is already on the {language} list ({action}).                                                                                                                                                                                                                                 |
| [W-MOD-06](web/moderation.dc.html#W-MOD-06)                                           | Confirmation | **Remove "{word}" from the {language} list?** New content with this word will no longer be flagged. · Remove word                                                                                                                                                                      |
| [W-MOD-07](web/moderation.dc.html#W-MOD-07)                                           | Error        | Enter a domain like example.com, without https:// or a path.                                                                                                                                                                                                                           |
| [W-MOD-07](web/moderation.dc.html#W-MOD-07)                                           | Info         | Scanning existing content for {domain}… → Scan finished: {n} items added to the queue                                                                                                                                                                                                  |
| [W-MOD-08](web/moderation.dc.html#W-MOD-08)                                           | Confirmation | **Turn on flag-only mode?** Nothing is refused… · Turn on                                                                                                                                                                                                                              |
| [W-MOD-01](web/moderation.dc.html#W-MOD-01)                                           | Banner       | Flag-only mode is on. Nothing is refused: content with blocked words, blocked domains or insecure links is published and flagged to this queue.                                                                                                                                        |
| [W-ADMIN-06](web/admin.dc.html#W-ADMIN-06)                                            | Confirmation | They can use Solaris again from their next request, and their profile, reviews and messages become visible again.                                                                                                                                                                      |
| [W-ADMIN-07](web/admin.dc.html#W-ADMIN-07)                                            | Confirmation | The tick disappears everywhere, and they can no longer create public rooms. Their existing rooms stay. They are told in their notifications and can apply again.                                                                                                                       |
| [W-ADMIN-08](web/admin.dc.html#W-ADMIN-08)                                            | Conflict     | {admin} approved this application at {time}. Nothing was changed by you.                                                                                                                                                                                                               |
| [W-ADMIN-08](web/admin.dc.html#W-ADMIN-08)                                            | Empty        | No pending requests                                                                                                                                                                                                                                                                    |
| [W-ADMIN-08](web/admin.dc.html#W-ADMIN-08)                                            | Toast        | Approved @{username} as a verified {type}. They have been notified.                                                                                                                                                                                                                    |
| [W-ADMIN-05](web/admin.dc.html#W-ADMIN-05)                                            | Toast        | @{username} is suspended until {date}.                                                                                                                                                                                                                                                 |
| [W-ADMIN-04](web/admin.dc.html#W-ADMIN-04)                                            | Toast        | @{username} is now a {role}. It applies from their next request.                                                                                                                                                                                                                       |
| [W-MOD-01](web/moderation.dc.html#W-MOD-01)                                           | Conflict     | {name} removed this message at {time} · {reason}. Nothing was changed by you.                                                                                                                                                                                                          |
| [W-MOD-01](web/moderation.dc.html#W-MOD-01)                                           | Banner       | Flag-only mode: blocked words and domains also arrive here.                                                                                                                                                                                                                            |
| [W-MOD-02](web/moderation.dc.html#W-MOD-02)                                           | Toast        | Message removed. The author and {n} reporters were told.                                                                                                                                                                                                                               |
| [W-MOD-06](web/moderation.dc.html#W-MOD-06)                                           | Error        | "{word}" is already on the {list} list ({action}). Matching ignores case, so "{Word}" is the same word.                                                                                                                                                                                |
| [W-MOD-06](web/moderation.dc.html#W-MOD-06)                                           | Confirmation | New content with this word will no longer be flagged. Items already in the queue stay there.                                                                                                                                                                                           |
| [W-MOD-07](web/moderation.dc.html#W-MOD-07)                                           | Confirmation | Links to {domain} and its subdomains will be allowed again in new content. Removed content stays removed.                                                                                                                                                                              |
| [W-MOD-08](web/moderation.dc.html#W-MOD-08)                                           | Confirmation | Nothing is refused: blocked words, blocked domains and insecure links are published. Every match is flagged and sent to the queue instead.                                                                                                                                             |

## Differences to fix in the next export

Found by the per-screen audit (2026-11-15). The texts above are the intended wording; these
frames still show another one and should be aligned in the design project:

| Frames                                                                | Shows                                                                                                                                       | Should show (this file)                                          |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| W-SYSTEM-01.404-not-found, M-SYSTEM-01 (privacy-safety)               | This page isn't available. It may have been removed, or the link isn't right.                                                               | This page doesn't exist, or it's no longer available.            |
| M-NOTIF-01 (notifications, app prototype)                             | {name} approved your match. You can message now.                                                                                            | {name} accepted your match request                               |
| M-NOTIF-01 (notifications)                                            | Your review of {film} was removed.                                                                                                          | Your {content} was removed because it broke the community rules. |
| Notifications empty state: app prototype vs. W-NOTIF-02.all-caught-up | "Match requests, replies and reminders will appear here." / "Match requests, Movie Nights, events and release reminders will show up here." | one sentence for both, under **You're all caught up**            |

## E-MAILS

| ID                         | Subject                                   | Preheader                                                                          |
| -------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------- |
| [E-01](email/verify.html)  | Verify your Solaris e-mail                | Confirm your address to finish creating your account. The link works for 24 hours. |
| [E-02](email/attempt.html) | Someone tried to sign up with your e-mail | Your account is safe. If it was you, you can log in or reset your password.        |
| [E-03](email/reset.html)   | Reset your Solaris password               | Choose a new password. The link works for 30 minutes and only once.                |
| [E-04](email/changed.html) | Your Solaris password was changed         | Changed on {{changed_at}}. Your other sessions were logged out.                    |

Placeholders: `{{username}}`, `{{action_url}}`, `{{expires_in}}` ("24 hours" / "30 minutes"), `{{changed_at}}`, `{{login_url}}`, `{{reset_url}}`, `{{support_text}}`.

### E-01 body (plain text, identical wording in HTML)

```
Verify your e-mail

Hi {{username}},

Welcome to Solaris. Confirm that this e-mail address is yours to finish creating your account.

Verify e-mail:
{{action_url}}

The link works for {{expires_in}}.

If you didn't create a Solaris account, you can ignore this e-mail. The account will be removed in 7 days.

--
You get this e-mail because of an action on your Solaris account. Solaris will never ask for your password by e-mail.
{{support_text}}

Solaris · every profile is a small cinema
```

### E-02 body (plain text, identical wording in HTML)

```
Someone tried to sign up with your e-mail

Hi {{username}},

Someone, maybe you, tried to create a new Solaris account with this e-mail address. You already have an account with it, so no new account was created.

If it was you

Log in:
{{login_url}}

Reset your password, if you don't remember it:
{{reset_url}}

If it wasn't you

There's nothing to do. Your account is safe, and nobody can create a second account with this address.

--
You get this e-mail because of an action on your Solaris account. Solaris will never ask for your password by e-mail.
{{support_text}}

Solaris · every profile is a small cinema
```

### E-03 body (plain text, identical wording in HTML)

```
Choose a new password

Hi {{username}},

We got a request to choose a new password for your Solaris account. If you sign in with Google only, this sets your first password.

Choose a new password:
{{action_url}}

The link works for {{expires_in}} and can be used once. It opens in your browser.

If you didn't ask for this, ignore this e-mail; your password stays the same.

--
You get this e-mail because of an action on your Solaris account. Solaris will never ask for your password by e-mail.
{{support_text}}

Solaris · every profile is a small cinema
```

### E-04 body (plain text, identical wording in HTML)

```
Your password was changed

Hi {{username}},

The password for your Solaris account was changed.

Changed on: {{changed_at}}

All your other sessions were logged out. If this was you, there's nothing else to do.

If it wasn't you

Reset your password now. This logs out every session, including the one that made the change:
{{reset_url}}

Then check that the e-mail address on your account is still yours.

--
You get this e-mail because of an action on your Solaris account. Solaris will never ask for your password by e-mail.
{{support_text}}

Solaris · every profile is a small cinema
```
