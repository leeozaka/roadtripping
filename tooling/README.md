# Project tools

The tracked originals live here. Running `./setup.ps1 -Activate` copies them to the project's Codex discovery paths. It leaves unrelated files alone and stops on differences. Review diffs before updating an existing copy. Agent roles use [OpenAI's custom agent format](https://developers.openai.com/codex/subagents/). See [operating guide](../docs/agents.md).

Upstream files retrieved 2026-12-28 with their licenses, unmodified. No hooks, marketplace installation or global changes. The following are Git blob IDs, which identify the exact file contents even if upstream main moves. Verify with `git hash-object --no-filters <file>`. Review upstream changes and license again before replacing.

| Upstream | File | Git blob |
|---|---|---|
| [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail/tree/main/skills/ponytail) | skills/ponytail/SKILL.md | d64edd32265ba21cbf5270158f04e97d96925f27 |
| [MIT](https://github.com/DietrichGebert/ponytail/blob/main/LICENSE) | skills/ponytail/LICENSE | 715d483338cea4365f0d91a27799cf61226d6bcf |
| [anthropics/skills](https://github.com/anthropics/skills/tree/main/skills/frontend-design) | skills/frontend-design/SKILL.md | a5333457c414d20d625f307df945842c0952ecc3 |
| [Apache 2.0](https://github.com/anthropics/skills/blob/main/skills/frontend-design/LICENSE.txt) | skills/frontend-design/LICENSE.txt | f433b1a53f5b830a205fd2df78e2b34974656c7b |
| [petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop/tree/main/skills/no-ai-slop) | skills/no-ai-slop/SKILL.md | e2008aa08d688846b0373b83d7c3d33b85eaabdd |
| [Editing checklist](https://github.com/petergyang/no-ai-slop/blob/main/skills/no-ai-slop/eval.md) | skills/no-ai-slop/eval.md | e912b3e9246ded24b14116682c23702a4d083dc7 |
| [MIT](https://github.com/petergyang/no-ai-slop/blob/main/LICENSE) | skills/no-ai-slop/LICENSE | 644ebee1944d0e7d03c66a25977ff0a8a8e1c7ae |
| [Next Level Builder's UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/tree/336a501bafa5d34c3d91f39b45d35636d410252b/.claude/skills/ui-ux-pro-max) | skills/ui-ux-pro-max/SKILL.md | bf4593306c4fa9487cadeef295240305b5b1f7b1 |
| [MIT](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/336a501bafa5d34c3d91f39b45d35636d410252b/LICENSE) | skills/ui-ux-pro-max/LICENSE | 1e71cbf26660f31903807d099fe902c098fc7e4c |

UI/UX Pro Max uses the self-contained skill from the same pinned commit. Its `data/`, `references/` and top-level `scripts/*.py` are copied as-is from that skill directory. The bundled catalogs keep their source and license metadata.

The optional [`ui-ux-pro-max-cli` npm package](https://www.npmjs.com/package/ui-ux-pro-max-cli/v/2.15.0) is pinned separately to `2.15.0` ([source commit](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/tree/a38d04c3d5c298c851dbe5e6ee1965ee3de42cb5/cli), MIT). The [npm lockfile](../package-lock.json) records the package and dependency integrity hashes. The CLI bundles a different skill revision. See the [setup instructions](../docs/setup.md) for CLI usage.
