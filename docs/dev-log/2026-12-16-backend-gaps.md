# Backend gaps: one round to give the design what the API lacks

**Where:** `docs/backend-gaps/` (the plan, seven area specs, one prompt per owner), branch
`feat/backend-gaps` and its part branches.

## Why this round exists

The UI review (PR #324) compared every screen with the design in `design/`. After it, the frontend
was rebuilt from `design/` on a local branch. While rebuilding, the builders listed every place
where a frame shows something the API cannot give: a count, a date, a name, a route. The list had
85 rows in 7 areas. This round closes those gaps in the backend, after the feature freeze: the
coordinator decided that the freeze is no reason to leave a row out, and put a few features the
design shows back in scope (message replies, muting a room's counters, earlier invite codes, more
"Where to watch" countries, an English catalogue).

Every item traces to where it comes from: the UI review finding ids (UI-nnn) when there are any,
and always the design frame ids. Commits and PRs cite them, and use `fix(...)` only for a real
defect.

## How the owners work

1. **Contract stage first** (`feat/backend-gaps--contract`): one agent wrote every new DTO field,
   route, trait, port, adapter and the `state.rs` wiring, with placeholder bodies, regenerated the
   contract and the clients, and added the new security rows as `planned`. Four small items were
   done for real there because other areas build on them (BG-CHAT-02, BG-CHAT-15, BG-CHAT-17,
   BG-SCR-08).
2. **Then each owner fills their own crate** on `feat/backend-gaps--<area>` from
   `feat/backend-gaps`, with the prompt in `docs/backend-gaps/prompts/<login>.md`: test-first
   commits, the migration with its fixed name, the item's security rows turned `in force`. They
   never change shared files or the API contract; an agent that thinks a contract must change stops
   and reports.
3. **Order:** catalog and identity first, then profile and verification, then recommender, chat and
   notification, then screenings and moderation (`docs/backend-gaps/README.md`, "Order of work").
   A PR whose test needs another owner's code waits as a draft and merges `feat/backend-gaps` in
   when that code lands (never a rebase).

**Rule:** after a contract stage, `yarn api:generate` on an owner's branch must give no diff. If it
does, the owner changed the contract and the PR needs the contract owner's review.
