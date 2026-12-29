# Roadtripping

Build a private, responsive web app for group trips. Design for phone browsers first. Native apps are out of scope. Read [the product brief](docs/product.md), [security requirements](SECURITY.md), [decisions and open questions](docs/questions.md) and the relevant section of [the implementation plan](docs/implementation.md) before changing behavior.

## Delegation

The user-facing thread acts as [rt_main](tooling/codex/agents/rt_main.toml). Read and follow that profile directly when coordinating work. Never spawn a second coordinator. Leads and workers follow their assigned roles.

For development, fixes and investigations, the human directs the main thread. The main thread owns scope, contracts and integration. Explicitly delegate substantive work to the relevant area lead, who supervises small workers. Follow [the handoff guide](docs/agents.md). Keep one lead active by default. Small one-step tasks can stay local. Apply only the rules for your current role.

| Role | Owns |
|---|---|
| rt_main | User request, lead assignments, shared contracts, integration and final verification |
| frontend_lead | apps/web, UX, accessibility, browser tests |
| backend_lead | apps/api, API schema, Rust domain and cache |
| database_lead | db/migrations, query plans, constraints, grants, database tests |
| infra_lead | infra, setup, Compose, CI, operational checks |
| rt_analyst | One read-only investigation |
| rt_builder | One patch or fix with a focused test |

Leads brief workers, check their results and report to the main thread. Workers never delegate. Avoid concurrent writes to the same paths. Defer to the host's model, permission and concurrency limits. If custom roles are unavailable use the tracked instructions in tooling/codex/agents. Keep the user informed when working sequentially due to limitations.

## Engineering rules

- For documentation and interface copy, use [no-ai-slop](tooling/skills/no-ai-slop/SKILL.md) and its [checklist](tooling/skills/no-ai-slop/eval.md). Keep examples, distinguish decisions from proposals, and use the same names for the same actions.
- Keycloak handles sign-in. Rust checks trip membership. Every member sees the full trip. Only the creator can invite. Preserve each event’s local time zone and route through the hotel only when requested.

- For code and review use [Ponytail](tooling/skills/ponytail/SKILL.md). Check the repo, standard tools and maintained libraries first. Prefer a vetted crate for established problems. Explain any custom implementation and dependency cost. Keep tests, boundary validation and accessibility.
- For UI work use [Anthropic frontend design](tooling/skills/frontend-design/SKILL.md) and [our design guide](docs/design.md). Respect the phone-first brief and original assets.
- Rust owns permissions, validation, filtering, sorting, dates, distances, balances, display strings and cache invalidation. Astro renders responses and submits intent. No persistent client data, business rules, private browser caches or duplicate validation schemas.
- Scope every read and write to a verified trip member. No exposed photos, addresses, invitations or session material. Keep PostgreSQL authoritative. A successful mutation includes its revision and retry record in the same transaction.
- Represent money in minor units. Separate payer and beneficiaries. Never rewrite posted history. Prove [the ledger examples](docs/money.md) and concurrency behavior.
- Keep feeds, public discovery and trending outside this MVP. Never publish, send invitations, deploy or delete data without authorization.

## Before handoff

Run `node --test scripts/*.test.mjs` using a shell with glob expansion, or `node --test scripts/project.test.mjs`. Run relevant milestone checks from the implementation guide when those targets exist. Report changed paths, tests actually run, unresolved decisions and remaining risks. Update docs and fixtures alongside contract changes. Do not claim an unrun check passed.
