# Documentation

| Path                           | What is in it                                                                           |
| ------------------------------ | --------------------------------------------------------------------------------------- |
| `architecture.md`              | how the system is built: crates, layers, data ownership, events, security, contract     |
| `decisions/`                   | Architecture Decision Records: one file per decision, with its reasons and alternatives |
| `superpowers/specs/`           | feature designs written before implementation (`YYYY-MM-DD-<topic>-design.md`)          |
| `superpowers/plans/`           | step-by-step implementation plans (`YYYY-MM-DD-<feature>.md`)                           |
| `dev-log/`                     | short notes from working sessions: what changed, what went wrong, what we learned       |
| `testing/integration-tests.md` | cross-feature integration flows, their tests and gaps, the final regression plan        |
| `Charter.MD`, `ProjectPlan.md` | course deliverables (on their own branches until merged)                                |

The UI design (screens, e-mails, tokens, screen IDs) is not here but in `/design` (ADR 0019).

The `CLAUDE.md` files next to the code (root, each app, `services/api`, each crate, `db/`) hold
the rules for working in that folder; they are short and always current. These documents hold
the longer reasoning.
