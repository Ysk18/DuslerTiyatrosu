# Security review 2026-12

The "OWASP checklist review" of the plan (Security NFR, risk R-03), run on 2026-12-14.

- **Code reviewed:** `main` at 160fb382 (#250). The review read `develop` at 70cd26ab and
  694afbf3 just before that merge; `main` has the same code (the merge only adds
  `.prettierignore` lines and the Charter, Project Plan and Requirements Specification).
- **Result:** 68 findings: 2 high, 23 medium, 38 low, 5 info. No critical finding.
- **Outcome on 2026-12-24:** 63 findings fixed (the rest of 2 of them will not be done); 5 accepted as
  risks. The fixes are on `main` at 26212f2f (#513), except the second part of SR-42 (#518, #519),
  which is on `develop` and reaches `main` with its next merge. See "Outcome" below.
- **Tracking:** every finding is a GitHub issue labelled `security`, `severity:*` and `area:*`,
  listed in the tracking issue #253. All of them are closed.

"Method", "What held up" and the text of the findings describe the code as it was on 2026-12-14.
"Outcome" and the Outcome column were added on 2026-12-24.

## Method

Two passes. Every finding was then checked again against the code by a separate verifier,
which tried to refute it: 67 were confirmed, 1 stayed uncertain (SR-36, kept as low).
SR-21 turned out to be the same flaw as SR-02 and was closed as its duplicate. The
reviewers and verifiers were AI agents working from a written brief; the security owner
merged duplicates, spot-checked findings against the code and wrote the issues.

1. **Implementation review** (does the code do what the register and the ADRs say?). The code
   was split into eight areas: identity and kernel; profile and catalog; recommender and
   notification; chat and realtime; screenings and moderation; `services/api`, migrations,
   infrastructure, CI and dependencies; the web client; the mobile client. Each area was
   checked against the OWASP Top 10 (2021), against its rows in `docs/security.md` (every
   "Where" and every named test was looked up) and against the security rules of the ADRs.
   This pass took documented decisions and accepted risks as given.
2. **Design review** (are the decisions themselves safe?). The security decisions were
   threat-modelled in four groups: authentication and sessions (ADRs 0013, 0014, 0015, 0021,
   0027, 0032); roles, admin and authorization (ADRs 0003, 0010, 0016, 0017, 0020, 0023, 0026
   and the access policy); the social features (chat, screenings, recommender, notification,
   profile and moderation designs); platform and infrastructure (ADRs 0004, 0005, 0022, 0025,
   0028, 0030, 0031 and the catalogue design). The question was whether a decision can be
   abused even when it is built exactly as written. Every accepted risk in the register was
   examined again.

One finding (SR-03, any Admin can demote the other Admins) came from the team's own testing
during the review. It was a documented decision (ADR 0020, SEC-ID-18) and is reported as a
design flaw found late.

The review only read code: nothing was built, run or sent over the network. Dependency
advisories are left to the audit workflow (see SR-59), and nothing was tested against the
running staging server.

## What held up

- **Every area:** handlers take `Actor` (and `JsonBody`), hidden things answer `NotFound`,
  SQL binds every client value, and logs carry ids only. Every "Where" and named test of the
  register rows exists; a mechanical pass over the whole register found no dangling reference
  apart from `.claude/settings.json` (SR-69).
- **identity:** role checks come first in every admin handler and use case, and no bypass flag
  exists. The design pass kept the access-token model (no role in the token, one query per
  resolution), refresh rotation with reuse detection, the cookie winning over
  `X-Client: mobile` on refresh, the WebSocket ticket with its re-check, the order of checks in
  register and login (no e-mail enumeration), `X-Real-IP` trusted only from Caddy, and the
  lock-and-recheck rules for role changes and suspensions.
- **profile, catalog, recommender, notification:** visitor reads go through `AccessPolicy`,
  own-data writes are scoped to the user in SQL, and lists are bounded. SEC-REC-01 holds as an
  accepted risk.
- **chat, realtime, screenings, moderation:** every screenings use case checks membership
  through `chat`, staff routes check the role before reading input, and the WebSocket ticket
  stays out of logs.
- **web:** the access token lives only in memory; no `dangerouslySetInnerHTML` or browser
  storage; route parameters are encoded; `safeNext` and the production CSP hold.
- **mobile:** tokens live only in secure storage, nothing is logged, and the HTTP client only
  calls the generated client's relative paths.
- **Architecture decisions:** ADR 0003 rule 5 (security checked synchronously through
  `identity`), ADRs 0010, 0016, 0017, 0022, 0026, 0030 and 0032 held as written.

## Outcome

| Outcome                          | Findings | Which                                                  |
| -------------------------------- | -------- | ------------------------------------------------------ |
| Fixed                            | 61       | all others, both high findings (SR-01, SR-02) included |
| Fixed, the rest will not be done | 2        | SR-13, SR-52                                           |
| Accepted risk                    | 5        | SR-03, SR-05, SR-06, SR-30, SR-54                      |
| Duplicate (not counted)          | –        | SR-21, the same flaw as SR-02                          |

The outcomes come from the closed issues, the merged pull requests and the register rows. Every
pull request named below is on `main` (#518 and #519 on `develop`), and for 28 of the fixes the changed
code was looked up there. This was not a second review: the fixes were checked by their own tests,
CI and the review of their pull requests.

**Accepted risks.** The register row says why and what limits the risk.

- **SR-03** (SEC-ID-33): any Admin can still change another Admin's role. Each change needs the
  Admin's password or Google confirmation, every Admin gets an e-mail, and the limit is 10 an hour
  (#460, on top of SR-08's fix in #435).
- **SR-05** (SEC-03): a block hides nothing from a logged-out viewer of a public cinema. The block
  dialog now says what a block does (#435).
- **SR-06** (SEC-69): all security mail leaves through one sender with a daily quota, and each mail
  is tried once.
- **SR-30** (SEC-ID-31): every environment uses the same Google OAuth client. To be looked at again
  before real users come.
- **SR-54** (SEC-OPS-09): users behind one address share one request budget (#402).

**The rest will not be done** (decided on 2026-12-24; what remains is accepted).

- **SR-13** (SEC-OPS-10): the upload limits are checked before the body is read. Slow uploads can
  still hold all 4 upload places for up to 2 minutes, and other photo uploads are refused
  meanwhile; the rest of the site is not affected. A shorter read deadline or a minimum upload
  speed will not be built.
- **SR-52** (SEC-OPS-13): `docs/deployment.md`, "Taking staging down", says what to remove before the
  server is deleted. Nothing more will be done about the host name.

**Fixed in two parts.**

- **SR-42** (SEC-CHAT-05, SEC-CHAT-15): a public room passes only to a verified member (#442). A report
  of a room names who last wrote its texts, not the owner now, and a suspended member never
  inherits (#518, issue #516); the leave dialog says when the room will close instead (#519).
  Accepted: the name and the description share one recorded writer, so a new owner who changes only
  the name also counts as the writer of the old description.

Some fixed findings keep a smaller residual risk (for example SR-09, SR-26, SR-29, SR-36 and
SR-43). It is written in their register rows.

## Findings

Severity is the verifier's. "Register rows" are the rows of `docs/security.md` the finding
concerned at the time of the review; fixes also added new rows. "Outcome" names the pull request
that fixed the finding or recorded the decision.

Findings per area: identity 21, api-infra 13, chat 10, moderation 9, profile 5, recommender 4,
screenings 4, catalog 3, mobile 2, realtime 1, web 1, notification 1.

| Id    | Issue | Severity | OWASP    | Area                      | Owner                  | Register rows                       | Outcome                     | Finding                                                                                                                                                                         |
| ----- | ----- | -------- | -------- | ------------------------- | ---------------------- | ----------------------------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| SR-01 | #254  | high     | A04, A07 | identity                  | `eemreyazc`            | SEC-ID-21, SEC-68                   | Fixed (#435)                | The recovery from an unwanted Google link can be blocked or outrun by the thief, so a stolen access token or phished password becomes permanent access                          |
| SR-02 | #255  | high     | A01, A04 | moderation                | `itu-itis23-ciftcia22` | SEC-MOD-05                          | Fixed (#422)                | Any single Moderator decides which private text is copied into the staff queue (flag words, blocked-domain scan), and can block all posting                                     |
| SR-03 | #256  | medium   | A01      | identity                  | `eemreyazc`            | SEC-ID-18                           | Accepted (#460)             | Any Admin can take the Admin role from every other Admin, so one rogue or hijacked Admin account ends up the only Admin                                                         |
| SR-04 | #257  | medium   | A04, A07 | identity                  | `eemreyazc`            | SEC-31                              | Fixed (#435)                | A verified e-mail does not prove who set the password: a pre-registered account stays the attacker's after the owner verifies it, and Google auto-link merges the owner into it |
| SR-05 | #258  | medium   | A01, A04 | identity                  | `eemreyazc`            | SEC-03                              | Accepted (#435)             | A block is visible to, and bypassed by, the blocked user on any public cinema by logging out; SEC-03 accepts only the timing residual                                           |
| SR-06 | #259  | medium   | A04, A09 | identity                  | `eemreyazc`            | SEC-69                              | Accepted (#435)             | All security mail depends on one 500-a-day sender that a single address can use up, and each mail is tried once                                                                 |
| SR-07 | #260  | medium   | A04      | identity                  | `eemreyazc`            | –                                   | Fixed (#435)                | The per-IP auth limits let one machine on a shared address lock sign-in, token refresh, sign-up and reset mails for everyone behind it                                          |
| SR-08 | #261  | medium   | A04, A07 | identity                  | `eemreyazc`            | SEC-ID-01                           | Fixed (#435)                | An Admin's ordinary bearer session is enough to make a new Admin, silently; the accepted login risks were reasoned for ordinary users                                           |
| SR-09 | #262  | medium   | A01      | identity                  | `eemreyazc`            | SEC-ID-05                           | Fixed (#435)                | Hand-off link plants the attacker's session in a victim's browser (login CSRF) and logs the victim out first                                                                    |
| SR-10 | #263  | medium   | A07      | identity                  | `eemreyazc`            | SEC-61                              | Fixed (#435)                | Per-e-mail login failure limit lets anyone keep a known address locked out of password login                                                                                    |
| SR-11 | #264  | medium   | A04      | catalog                   | `akifdundar`           | SEC-CAT-01                          | Fixed (#325)                | The on-demand TMDB budget is the only bound on database growth: the 30-day eviction is not built and failures are retried on every view                                         |
| SR-12 | #265  | medium   | A04      | profile                   | `cigdemahmet27`        | SEC-PROF-10                         | Fixed (#427)                | One account can empty a film's review page for everyone by filling the 3001-review window                                                                                       |
| SR-13 | #266  | medium   | A04      | profile                   | `cigdemahmet27`        | SEC-PROF-01, SEC-OPS-10             | Fixed (#429), rest accepted | Photo upload buffers up to 5 MB per request before the write limit and photo limit are checked                                                                                  |
| SR-14 | #267  | medium   | A04      | profile                   | `cigdemahmet27`        | SEC-PROF-03                         | Fixed (#427)                | Shelves sorted by release year and yearly statistics read a user's whole diary with no cap                                                                                      |
| SR-15 | #268  | medium   | A01, A04 | recommender               | `Ysk18`                | SEC-REC-07                          | Fixed (#340)                | Movie Night suggestions are an exact oracle for a match's private diary (SEC-REC-07's reasoning does not hold)                                                                  |
| SR-16 | #269  | medium   | A04      | chat                      | `tahacali`             | SEC-CHAT-08                         | Fixed (#441)                | A block hides a member's messages from the room owner and room moderators, so blocking them evades room moderation                                                              |
| SR-17 | #270  | medium   | A04      | chat                      | `tahacali`             | SEC-NOTIF-03                        | Fixed (#438)                | Spoiler mark and unmark have no rate limit: a room owner can loop notices and frames at a member                                                                                |
| SR-18 | #271  | medium   | A01      | moderation                | `itu-itis23-ciftcia22` | SEC-07                              | Fixed (#420)                | A staff member who is reported can read who reported them, for open and closed items                                                                                            |
| SR-19 | #272  | medium   | A04      | moderation                | `itu-itis23-ciftcia22` | SEC-ID-16                           | Fixed (#425)                | A Moderator can file the report and decide it alone, on content hidden from them, and no one can undo the removal                                                               |
| SR-20 | #273  | medium   | A04      | moderation                | `itu-itis23-ciftcia22` | –                                   | Fixed (#426)                | A user who blocks their victim, or sets Profile to private, cannot be reported by that victim                                                                                   |
| SR-21 | #274  | –        | –        | moderation                | –                      | –                                   | Duplicate                   | Duplicate of SR-02 (#255), closed                                                                                                                                               |
| SR-22 | #275  | medium   | A04      | moderation, screenings    | `itu-itis23-ciftcia22` | –                                   | Fixed (#424)                | Movie Nights and Film Events of a deleted account are outside moderation: no report, no domain scan, no staff removal                                                           |
| SR-23 | #276  | medium   | A01      | screenings                | `itu-itis23-ciftcia22` | SEC-SCR-06                          | Fixed (#421)                | Movie Night job notices still reach a user across a block in a private conversation, and the victim cannot leave the night                                                      |
| SR-24 | #277  | medium   | A04      | moderation, screenings    | `itu-itis23-ciftcia22` | SEC-MOD-04                          | Fixed (#423)                | Film Event text written by a room owner or moderator is attributed to the event's creator in the moderator queue                                                                |
| SR-25 | #278  | medium   | A04      | screenings                | `itu-itis23-ciftcia22` | SEC-SCR-01                          | Fixed (#419)                | The shared 60-writes-a-minute limit does not stop one account flooding a room and its members' notifications with Movie Nights and Film Events                                  |
| SR-26 | #279  | medium   | A04      | api-infra                 | `akifdundar`           | SEC-CAT-03, SEC-OPS-09              | Fixed (#326)                | The per-IP budget counts requests, not cost: one anonymous client running short catalogue searches can hold all 10 database connections                                         |
| SR-27 | #280  | low      | A07      | identity                  | `eemreyazc`            | –                                   | Fixed (#435)                | A web session made by a hand-off code outlives the app session that created it, for up to 90 days                                                                               |
| SR-28 | #281  | low      | A01, A04 | identity                  | `eemreyazc`            | –                                   | Fixed (#435)                | A Google sign-up publishes the local part of the user's e-mail address as their public username                                                                                 |
| SR-29 | #282  | low      | A04      | identity                  | `eemreyazc`            | SEC-ID-04                           | Fixed (#435)                | Deleting an account frees the e-mail and username at once and drops blocks and sanction history, so a reported user sidesteps a pending suspension and returns as the same name |
| SR-30 | #283  | low      | A04, A07 | identity                  | `eemreyazc`            | –                                   | Accepted (#456)             | One Google OAuth client for localhost, staging and production, with no nonce: an ID token obtained in any environment is a login in every other                                 |
| SR-31 | #284  | low      | A07      | identity                  | `eemreyazc`            | SEC-64                              | Fixed (#435)                | Password change can overwrite a concurrent password reset (no compare-and-swap on the old hash)                                                                                 |
| SR-32 | #285  | low      | A03      | identity                  | `eemreyazc`            | SEC-ID-06                           | Fixed (#435)                | E-mail validation accepts mailbox syntax that the mailer rewrites, so one mailbox has unlimited distinct account e-mails                                                        |
| SR-33 | #286  | low      | A07      | identity                  | `eemreyazc`            | SEC-ID-23                           | Fixed (#435)                | Google sign-up with an address Google does not vouch for creates a verified account and keeps its Google link after the real owner's reset                                      |
| SR-34 | #287  | low      | A04      | identity                  | `Ysk18`                | SEC-VER-01                          | Fixed (#355)                | The blue tick survives a username change, so a verified account can rename itself into someone else                                                                             |
| SR-35 | #288  | low      | A04      | identity                  | `eemreyazc`            | SEC-69                              | Fixed (#435)                | Identity's per-IP rules key on the full IPv6 address while the global budget keys on the /64                                                                                    |
| SR-36 | #289  | low      | A04, A08 | catalog                   | `akifdundar`           | –                                   | Fixed (#329)                | "Coming Soon" publishes whatever TMDB lists for Turkey: openly editable text and posters bypass the moderation filter                                                           |
| SR-37 | #290  | low      | A04      | profile                   | `cigdemahmet27`        | SEC-PROF-04                         | Fixed (#428)                | A moderator-removed review can be written again after DELETE /api/diary/{entry_id}/review                                                                                       |
| SR-38 | #291  | low      | A04      | profile                   | `cigdemahmet27`        | SEC-PROF-06                         | Fixed (#430)                | JPEG cleaning stops at the first scan: later segments and data after the end of the image are stored and served                                                                 |
| SR-39 | #292  | low      | A04      | recommender               | `Ysk18`                | SEC-REC-02                          | Fixed (#356)                | The "also liked" minimum of 3 likers counts accounts, so two extra accounts can reveal which films a private user rated highly                                                  |
| SR-40 | #293  | low      | A09      | recommender               | `Ysk18`                | –                                   | Fixed (#353)                | A failed recommender event handler logs the whole event: user id and the film they rated                                                                                        |
| SR-41 | #294  | low      | A01      | chat                      | `tahacali`             | –                                   | Fixed (#442)                | "Public rooms only for verified accounts" is checked at creation only: rooms survive revocation and pass to unverified owners                                                   |
| SR-42 | #295  | low      | A04      | chat                      | `tahacali`             | SEC-CHAT-05                         | Fixed (#442, #518, #519)    | Automatic ownership succession makes an unwilling member the accountable author of the room's texts, and lets an unverified account own a public room                           |
| SR-43 | #296  | low      | A04      | chat                      | `tahacali`             | SEC-CHAT-09                         | Fixed (#442)                | SEC-CHAT-09 understates the risk: three room moderators of one room count as three marks on the same day                                                                        |
| SR-44 | #297  | low      | A04      | chat                      | `tahacali`             | –                                   | Fixed (#442)                | A match can use up a user's 100-room slots with conversations that can never be left                                                                                            |
| SR-45 | #298  | low      | A01      | chat                      | `tahacali`             | SEC-CHAT-08                         | Fixed (#438)                | A block does not hide a private conversation on the routes that skip ChatService::ensure_member                                                                                 |
| SR-46 | #299  | low      | A07      | chat                      | `tahacali`             | SEC-CHAT-02                         | Fixed (#438)                | The 10-wrong-codes-per-user limit is overshot by parallel requests (peek, then check after the lookup)                                                                          |
| SR-47 | #300  | low      | A01      | chat, realtime            | `tahacali`             | SEC-CHAT-01                         | Fixed (#439)                | A room subscription outlives the membership when the request is dropped between the commit and the hub update                                                                   |
| SR-48 | #301  | low      | A04      | chat                      | `tahacali`             | SEC-CHAT-02                         | Fixed (#438)                | The per-address invite-code limit counts successful joins, so one user can lock join-by-code for a shared address                                                               |
| SR-49 | #302  | low      | A04      | moderation                | `itu-itis23-ciftcia22` | SEC-22                              | Fixed (#417)                | The blocked-domain check is bypassed by Unicode spellings of a host (IDN vs punycode, fullwidth letters, soft hyphen)                                                           |
| SR-50 | #303  | low      | A09      | moderation                | `itu-itis23-ciftcia22` | SEC-MOD-05                          | Fixed (#418)                | Changing or removing a word-list entry or a blocked domain leaves no trace, so a Moderator can turn blocking off entry by entry                                                 |
| SR-51 | #304  | low      | A05, A07 | api-infra                 | `akifdundar`           | SEC-ID-25, SEC-100                  | Fixed (#410)                | Staging's free Azure host name shares a registrable domain with every Azure customer, so a sibling host can plant the refresh cookie                                            |
| SR-52 | #305  | low      | A05, A07 | api-infra                 | `akifdundar`           | –                                   | Fixed (#330), rest accepted | Deleting the resource group after the demo releases the staging host name to anyone, while app builds and the Google OAuth client still trust it                                |
| SR-53 | #306  | low      | A04, A05 | api-infra                 | `akifdundar`           | SEC-OPS-02                          | Fixed (#403)                | The API's runtime database role owns every schema and may run DDL, so SEC-OPS-02 limits far less than its row claims                                                            |
| SR-54 | #307  | low      | A04      | api-infra                 | `akifdundar`           | SEC-OPS-09                          | Accepted (#402)             | The shared-address residual is a denial of service, not only a capacity limit: one client takes the whole budget and logged-in users have none of their own                     |
| SR-55 | #308  | low      | A05      | api-infra                 | `akifdundar`           | SEC-40                              | Fixed (#328)                | Missing S3_* settings silently select the in-memory photo store on any server; only a checklist line says not to                                                                |
| SR-56 | #309  | low      | A08      | api-infra                 | `akifdundar`           | SEC-OPS-06                          | Fixed (#328)                | Swagger UI at /api/docs runs third-party script from unpkg on the app's origin without Subresource Integrity                                                                    |
| SR-57 | #310  | low      | A08      | api-infra                 | `akifdundar`           | –                                   | Fixed (#327)                | Third-party GitHub Actions are referenced by mutable tags, including in the job that can push the deployed images                                                               |
| SR-58 | #311  | low      | A08      | api-infra                 | `akifdundar`           | SEC-OPS-04                          | Fixed (#327)                | Running the Deploy workflow by hand on any branch pushes that branch's images under the `develop` tag                                                                           |
| SR-59 | #312  | low      | A06      | api-infra                 | `akifdundar`           | SEC-50                              | Fixed (#327)                | The weekly dependency audit that SEC-50 claims never runs: the schedule lives only on develop                                                                                   |
| SR-60 | #313  | low      | A02      | api-infra                 | `akifdundar`           | SEC-OPS-01                          | Fixed (#328)                | `sslmode=require` does not authenticate the database server, and the API accepts a DATABASE_URL without any TLS mode                                                            |
| SR-61 | #314  | low      | A05      | api-infra                 | `akifdundar`           | SEC-OPS-11                          | Fixed (#328)                | Two guards of SEC-OPS-11 (staging-only, never the public seed password) sit in the binary's `main` and have no test                                                             |
| SR-62 | #315  | low      | A07      | web, identity             | `eemreyazc`            | SEC-WEB-03                          | Fixed (#435)                | Log out reports success when the server call fails, and the refresh cookie signs the user back in on the next load                                                              |
| SR-63 | #316  | low      | A02      | mobile                    | `itu-itis23-ciftcia22` | SEC-MOB-02                          | Fixed (#416)                | SEC-MOB-02 cites platform HTTPS controls that do not apply to the app's Dart HTTP client                                                                                        |
| SR-64 | #317  | low      | A07      | mobile, identity          | `eemreyazc`            | SEC-MOB-04                          | Fixed (#435)                | In-flight refreshes and 401 retries are not tied to the session that started them                                                                                               |
| SR-65 | #318  | info     |          | identity                  | `eemreyazc`            | –                                   | Fixed (#435)                | `Me.passkey_count` doc comment still says "Always `0` until auth-passkey", although passkeys are not built (ADR 0032)                                                           |
| SR-66 | #319  | info     | A03      | catalog                   | `akifdundar`           | SEC-20                              | Fixed (#330)                | SEC-20 claims no string-built SQL, but three catalog queries are built with format! under AssertSqlSafe                                                                         |
| SR-67 | #320  | info     | A04      | notification, recommender | `tahacali`, `Ysk18`    | SEC-NOTIF-02, SEC-REC-01, SEC-ID-08 | Fixed (#354)                | Three register cells for these crates are out of date or name a test that does not exist                                                                                        |
| SR-68 | #321  | info     | A10      | moderation                | `itu-itis23-ciftcia22` | SEC-90                              | Fixed (#415)                | SEC-90 is stale: it plans a private-address check for a link checker that moderation never built as a fetcher                                                                   |
| SR-69 | #322  | info     |          | api-infra                 | `akifdundar`           | SEC-104                             | Fixed (#330)                | CLAUDE.md says `.env` files are blocked for Claude in `.claude/settings.json`, but that file is not in the repository                                                           |

## Corrected register cells

SR-66 to SR-69 were about documents, not code. They were corrected on `develop`:

- SEC-20 says how SQL text is put together, only from constants (#330).
- SEC-NOTIF-02, SEC-REC-01 and SEC-ID-08 match the code again (#354).
- SEC-90 records that no user link is fetched (#415).
- `.claude/settings.json` is in the repository, as `CLAUDE.md` says, and SEC-104 says what it does
  not stop (#330).
