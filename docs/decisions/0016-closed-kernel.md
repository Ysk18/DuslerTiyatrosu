# 0016. The kernel is closed: changes need an ADR

- **Status:** Accepted
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc
- **Amends:** [0010](0010-kernel-conventions.md) (adds error codes, the actor resolver and the change rule)

## Context

Every crate and both clients depend on `kernel`, and it needs two reviews. The authentication
design (ADR 0013) needs a few kernel additions: new error variants, an actor resolver with
extractors, the session on `Actor`, and a `SessionsRevoked` event. Nobody has built on the kernel yet, so now is the
cheapest moment to change it. After that, a habit of "just put it in the kernel" would turn it
into a shared dumping ground and make every feature PR a two-review PR.

## Decision

- All kernel changes of the authentication design land together in one part
  (`feat/identity-auth-core--kernel`): `AppError::{EmailNotVerified, AccountSuspended}`,
  `AppError::RateLimited { retry_after_secs }`, the `ActorResolver` trait and
  `ActorResolverHandle`, the `Actor` / `Option<Actor>` extractors,
  `DomainEvent::SessionsRevoked`, the `SessionId` id type and the `Actor::session` field.
- After that the kernel is **closed**. Two kinds of change stay free (mention them in the PR
  description): a new `DomainEvent` variant and a new id type.
- Any other kernel change needs an ADR first that explains why the code cannot live in an area
  crate (or behind a trait owned by the lower crate), then the two reviews in CODEOWNERS.
- Error codes are part of the API contract: `email_not_verified` and `account_suspended` join
  the list in ADR 0010.

## Consequences

- The kernel stays small and stable; areas own their helpers (e.g. `identity::RateLimiter`,
  `identity::Mailer`) until a real second user appears.
- Moving a helper into the kernel later costs an ADR, which is the point.

## Alternatives considered

- **Keep the existing rule only ("add when two areas need it"):** easy to argue case by case;
  does not stop gradual growth.
- **Freeze without any exception:** events and ids are added by every feature; requiring an ADR
  for each would be noise.
