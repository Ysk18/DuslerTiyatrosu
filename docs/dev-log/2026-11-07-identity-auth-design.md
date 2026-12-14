# 2026-11-07: Identity authentication design

Design session for T-01 (and the contracts T-02/T-04 and other areas need). No code changed;
the result is the spec, ADRs 0013–0016, the security register and the implementation plan
(task branch `docs/identity-auth-design`).

## What was decided

- Own authentication (not Supabase Auth): e-mail + password with mandatory verification,
  Google sign-in with auto-linking to verified accounts, optional passkeys; JWT access tokens
  (15 min) resolved with one query per request; strictly rotating refresh tokens; refresh
  cookie on the web, body tokens on mobile; single-use WebSocket tickets.
- E-mail over SMTP: Mailpit in the dev container, Gmail on staging until the domain exists,
  then Resend. No verification bypass.
- In-memory keyed rate limits; client IP from `X-Real-IP` set by Caddy and trusted only from
  `TRUSTED_PROXIES`.
- The kernel gets one batch of changes in auth-core, then is closed (ADR 0016).
- A security register (`docs/security.md`) collects every measure for the final presentation.

## Pitfalls noticed

- `.claude/worktrees/` is not git-ignored, so the session's worktree lives outside the repo
  (`~/DuslerTiyatrosu-worktrees/<task>`). Run `yarn install` in a new worktree before committing:
  the husky/lint-staged hooks need `node_modules`.
- `CLAUDE.md` says `.env` reads are blocked for Claude in `.claude/settings.json`, but that file
  does not exist yet (SEC-104 in the register).
- The Supabase dashboard has auth e-mails, but only inside Supabase Auth and limited to a few
  test mails per hour: not an option for our own auth (ADR 0014).

## Open

- Where reports are stored (identity or moderation), how admin statistics are collected, and
  the final list of privacy sections (spec §16).
- Google OAuth client ids, the staging Gmail account, and the domain checklist (ADR 0014).

## Action items

Instructions for agents live in each area's `CLAUDE.md` ("Using identity") and in spec §20;
this list is for people. Tick items off in later dev-log entries.

| Who                   | What                                                                                                                                                                              | When                           |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------ |
| @cigdemahmet27        | Review the kernel and `services/api` decisions (PR #23, ADR 0016); web API client: access token in memory, single-flight refresh with Web Locks; confirm the privacy `Scope` list | before auth-core's kernel part |
| @tahacali             | Review the `/ws` ticket handshake and `SessionsRevoked`; build the hub's per-session disconnect                                                                                   | with WBS-16.6                  |
| @itu-itis23-ciftcia22 | Mobile token rules (`X-Client: mobile`, secure storage, single-flight refresh); decide with @eemreyazc where reports live                                                         | before authz-reports           |
| @Ysk18                | Implement `RelationshipLookup`; use the fixed demo user ids in rating seeds; optionally restrict the repo to merge commits only (ADR 0011)                                        | before authz-policy            |
| @akifdundar           | Review Mailpit, the `X-Real-IP` Caddy change and new workspace dependencies (auth-core); add the new env vars and secrets to deployment; run the domain checklist (ADR 0014)      | auth-core PR, deployment       |
| @eemreyazc            | Create Google OAuth client ids (web, iOS, Android); set up the staging Gmail sender (with @akifdundar); add a shared `.claude/settings.json` blocking `.env` reads (SEC-104)      | before auth-google / staging   |
