# Specs and plans

Working documents for larger features, used by the Claude Code **superpowers** plugin and by
anyone planning a feature before coding it.

- `specs/YYYY-MM-DD-<topic>-design.md`: the agreed design of a feature (what and why, data,
  API, edge cases, tests). The brainstorming skill writes here after the design is approved.
- `plans/YYYY-MM-DD-<feature>.md`: the step-by-step implementation plan derived from a spec
  (files to touch, tests to write, order of work). The writing-plans skill writes here.

Rules:

- A spec or plan is committed in the same PR as the first implementation step, or in its own
  `docs/` PR when it is reviewed first.
- Specs describe one feature; decisions that affect the whole project go to `docs/decisions/`.
- When the implementation differs from the plan, update the plan or note why at its end.
