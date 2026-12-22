# Agent skills

Instructions that coding agents load for a specific kind of work. Each folder has a `SKILL.md`, in the [Agent Skills](https://agentskills.io) format.

- **One copy.** Edit skills here. `.claude/skills/` only links to this folder, so Claude Code can find them.
- **Which to use when** is in [`AGENTS.md`](../../AGENTS.md).

## Where they come from

| Skills | Source | Version | License |
| --- | --- | --- | --- |
| `tourkada-company-isolation` | Written for Tourkada | | |
| `ai-sdk`, `auth-and-authorization`, `database-and-models`, `inertia-frontend`, `queues-and-workflows`, `testing-laravel-rust-apps`, `upgrading-laravel-rust`, `validation-and-input`, `writing-laravel-rust-apps` | The Laravel for Rust starter | `laravel-rust` 0.4 | MIT ([`LICENSE-laravel-starter.md`](../../LICENSE-laravel-starter.md)) |
| `impeccable` | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | `863e10a` | Apache 2.0 ([`LICENSE`](impeccable/LICENSE), [`NOTICE.md`](impeccable/NOTICE.md)) |
| Everything else | [mattpocock/skills](https://github.com/mattpocock/skills) | `6634aff` | MIT ([`LICENSE-mattpocock-skills.md`](LICENSE-mattpocock-skills.md)) |

## What is left out

The text of third-party skills is unchanged, so they can be compared with their source on update.

- **Impeccable's `scripts/` folder and hook.** Its launcher downloads and runs a program we haven't reviewed. The skill's "Launcher unavailable" path covers this.
- **Matt Pocock's `code-review`.** Claude Code has its own command with that name, and the other skills use it.
- **The `agents/openai.yaml` files**, which are settings for another tool.

## Keeping them true

- Tourkada's own rules go in `AGENTS.md`, `docs/agents/` or `tourkada-company-isolation`, not into third-party skills.
- When a rule changes, update the skill that states it in the same commit.
- A new skill needs a folder here, a link in `.claude/skills/` and a line in `AGENTS.md`.
