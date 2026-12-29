# Operating the team

The main thread follows [rt_main](../tooling/codex/agents/rt_main.toml) through [AGENTS.md](../AGENTS.md). It uses your selected model and delegates directly to area leads. You can describe the task without naming a lead. For example, if you ask why a purchase appeared twice, the coordinator can ask the backend lead to trace the request and bring in the database lead if the evidence points to a missing constraint.

[OpenAI's Codex subagent guide](https://developers.openai.com/codex/subagents/) describes local roles, model settings, orchestration and context cost. [Project skills](https://developers.openai.com/codex/skills/) supply repeatable procedures. [Model catalog](https://developers.openai.com/api/docs/models) and [API pricing](https://developers.openai.com/api/docs/pricing/) are references. Account entitlements and actual Codex usage vary. A cheaper model can still cost more if given repeated context or excessive retries.

## Check that delegation works

1. Review [tracked definitions](../tooling/codex/agents/) and [skill provenance](../tooling/README.md). Run the [activation step](setup.md). The main thread remains the user's own thread, with no root model override.
2. Open a fresh trusted local project session. Check the project configuration and skill picker. Ask for a read-only exercise using the example below. Inspect the agent tree or CLI `/subagents` and the chosen models before giving it write tasks.
3. Verify the lead returns a worker finding and its own independent review. Verify the exercise produced no edits. A prompt requesting read-only work is a behavioral instruction. Set a read-only parent sandbox if enforcement is needed. Children inherit the parent's permissions.

> Check whether Ana gets reimbursed when she buys water for Bia and Caio. Delegate the investigation and verify the amounts against docs/money.md. No file changes.

Expect rt_main to choose backend_lead, who assigns rt_analyst to trace the example. The main thread should verify that Bia owes 501 centavos and Caio owes 500, covering Ana’s full 1001 centavos.

## How a task travels

| Stage | Decision and output |
|---|---|
| Main thread | Restate the user outcome and acceptance example. Identify the contract owner. Assign one lead, explicit paths and the checks that close the task. Keep shared decisions in this thread. |
| Area lead | Inspect existing code and library options. Issue a short self-contained brief. Prefer a fresh worker context with just the relevant paths. Check the first blocker, redirect scope drift and stop redundant work. |
| Analyst | Luna high for one trace, comparison or test gap. Return file references and evidence. |
| Builder | Terra medium for a bounded implementation or fix and a regression check. Return the diff summary and commands. |
| Area lead | Sol medium reviews actual changes and runs area tests. Return a failed check once for correction. If still failing, diagnose or escalate with evidence. |
| Main thread | Sequence dependent areas, inspect integration, run end-to-end checks and give the user one summary with open risks. |

Here is a sample assignment for a purchase.

> Database lead, implement the unique retry key for purchase posting in db/migrations and db/tests only. Consult docs/money.md. Delegate the test to a worker. Two submissions with one key must produce exactly one ledger entry. Show the fresh migration and concurrency test results. Stop if the API contract needs to change.

For this feature, build the database constraints first, then the API behavior and web checkout. Infra can prepare a disposable test service independently. A lead asks the main thread to schedule another area. Never let two workers edit a migration or generated client together.

## Cost and fallback

- The project sets three concurrent child threads across the session. Budget one active lead plus one worker, with a second worker only when independent. Close completed threads promptly. Keep the tree to main → lead → worker by instruction. Do not rely on an undocumented depth setting.
- Reuse the same worker for clarifications. Pass short evidence instead of whole transcripts. Track model, elapsed time, retries and available usage metrics for the first three tasks. Compare with a single-agent baseline before increasing concurrency.
- These model IDs appeared in the setup session's selectable catalog. If unavailable, use an allowed small model and disclose the substitution. Never silently escalate to a costly model. If nesting is disabled, the main thread dispatches the lead's brief to a sibling and returns the result to that lead. If delegation is unavailable, execute sequentially and say so.
- Use Ponytail for code, frontend-design for interface work and no-ai-slop for writing and editing. The TOML files and AGENTS.md define how agents work together.
