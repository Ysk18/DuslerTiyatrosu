# Regression steps: identity flows (F3, F4, F5, admin, Google sign-in)

Owner: @eemreyazc. The manual cross-feature pass of the final regression (Day 1, 13:00) for the
identity flows of [the integration plan](integration-tests.md), on **web** and **Android**.
Every step names what to do and what must be seen; anything else is a failure to file as a
`regression` issue (platform, step number, expected vs actual).

## Before you start

- `yarn db:reset && yarn dev`, on the `regression-1` tag. Web: http://localhost:8080. Android:
  the debug APK of the tag on the emulator (`http://10.0.2.2:8080`).
- Accounts from the demo seed (password in `db/seed/README.md`): **ada** and **baran** (users),
  **moderator**, **admin**. Use two browsers (or web + Android) so two accounts are logged in at
  once. Run the steps on web first, then repeat them on Android with the same accounts after a
  new `yarn db:reset`.
- A film both users can open: any film of the seed's catalogue (below: _the film_).
- Some screens come with open PRs: privacy and blocking with #146 (web) and #147 (Android),
  account settings on Android with #144, admin with #150 (web only; admin is desktop-only),
  Google sign-in with #151. If one is not merged at the tag, mark its steps **skipped (not
  merged)** in the Test Report and do the API part through Swagger (`/api/docs`) instead.

## F4. Blocking and privacy (`404` for hidden things)

1. **ada** rates and reviews _the film_ (log it with stars, then write a review), adds a film to
   her watchlist and makes a list with one film.
2. **baran** opens ada's cinema (`/u/ada` on web; search → ada on Android): lobby, diary,
   watchlist, lists, the list, stats. All show. ada's review is on _the film_'s page.
3. **ada** blocks baran (web: baran's cinema → menu → Block; Android: baran's cinema → ⋮ →
   Block). Expected: the blocked list (Settings → Blocked users) shows baran.
4. **baran** reloads ada's cinema and the list link from step 2. Expected: "not found" for each,
   never "forbidden" or an empty cinema with ada's name; ada's review is gone from _the film_'s
   page. ada sees the same for baran's cinema and review.
5. Log out (guest). Expected: ada's and baran's cinemas and reviews show as normal.
6. **ada** unblocks baran (Settings → Blocked users → Unblock). Expected: step 2 is true again
   for both.
7. **ada** sets Diary and Reviews to **Private** (Settings → Privacy). **baran** and a guest:
   diary "not found", lobby and watchlist show, ada's review missing from _the film_'s page; the
   film's average rating and rating count are unchanged. ada still sees her diary and review.
8. **ada** sets Diary back to Public, Reviews stays Private. **baran**: the diary shows the entry
   without the review text.
9. **ada** sets **Profile** to Private (other sections Public). **baran** and a guest: every
   section of ada's cinema is "not found" and her review is missing from _the film_'s page.
10. **moderator** browses ada's cinema with step 9 in place. Expected: "not found", like anyone
    (staff see hidden content only in the moderation queue, FR-02.4). Reset ada's privacy to
    Public afterwards.

## F5. Suspension (with #148 / #150 merged; otherwise suspend through Swagger as `admin`)

1. **baran** rates _the film_ and reports ada (her cinema → Report). **ada** is logged in on a
   second device or browser, with Rooms open (the realtime socket is connected).
2. **admin** (web, Admin → Users → ada) suspends ada with a reason and no end date. Expected:
   the user page shows ada as suspended, with the reason in her history.
3. **ada**'s next action on any device. Expected: the "Account suspended" screen (web and
   Android), and her open Rooms screen stops receiving (the socket closes; it does not
   reconnect).
4. **baran**: ada's cinema is "not found"; her review is gone from _the film_'s page and the
   rating count drops by one.
5. **moderator**: baran's report of ada from step 1 still shows in the queue.
6. **admin** lifts the suspension with a reason. Expected: ada uses the app again **without
   logging in again**; step 2 of F4 is true again for baran.
7. **admin** tries to suspend **moderator**. Expected: refused ("demote them first"), and
   nothing changes.

## Admin roles (#148 / #150, web only)

1. **baran** reads the moderation queue (Swagger: `GET /api/moderation/queue` with baran's
   token, or the queue screen once #124 is merged). Expected: `403`.
2. **admin** makes baran a Moderator (Admin → Users → baran → Role). Expected: baran's **next**
   request reads the queue (`200`), without logging in again.
3. baran, as Moderator, browses a private section of ada's: still "not found". baran reports
   ada's review: accepted, and it reaches the queue with its text.
4. **admin** makes baran a User again. Expected: the queue is refused again on baran's next
   request.
5. **admin** opens Admin → Statistics. Expected: the counts load. **ada** opening `/admin`:
   refused (no admin screens for users).

## F3. Account deletion

1. **ada** fills her cinema (rating, review, list, watchlist, photo, bio) and **baran** reports
   her review.
2. **ada** deletes her account (web: Settings → Account → Delete account; Android: Settings →
   Account → Delete account) with a **wrong** password first. Expected: "wrong password", and
   nothing is deleted (her cinema still shows to baran).
3. **ada** deletes with the right password. Expected: she is logged out on every device; her
   other device's next action goes to the log-in screen.
4. **baran**: `/u/ada` and the list link are "not found"; _the film_'s page no longer has her
   review or rating.
5. **moderator**: the queue item of her review still shows the text, with "ada (deleted)" or
   her name and no link to the account.
6. Register a new account with username **ada** (any new e-mail). **baran** sees an empty
   cinema: no photo, bio, diary, lists or review from the old ada.
7. **admin** tries to delete their own account. Expected: refused ("an Admin account cannot be
   deleted"), and nothing changes.

## Google sign-in (#151)

Needs a Google test account and the OAuth client of the dev setup (see #151); skip with a
reason in the Test Report if there is none on the day.

1. Web: Log in → **Continue with Google** with a Google account that has no Solaris account.
   Expected: a new Solaris account, logged in, with no password set.
2. Android: the same with the Google button on the welcome screen.
3. The same Google account signs in again on the other platform. Expected: the same account,
   not a second one.
4. Settings → Account → Delete account on this Google-only account. Expected: it asks for a
   Google confirmation (not a password); after it, steps 3–6 of F3 hold for this account.
