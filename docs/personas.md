# Personas

_Who this product is for. Loaded by review-design, plan-design-review, and qa.
Keep terse — this is agent context, not a PM document._

## Alexandre — solo crate maintainer

- **Context:** Saturday, `mekanics/logcraft`, one-tech Rust crate, laptop. He is the only GitHub collaborator. He runs `logcraft gen` on a change and `logcraft bundle` when he tags. Canonical file is already `CHANGELOG.md` at the repo root.
- **Goals:** (1) Record a change in one `gen` and keep coding. (2) Cut a release with `bundle` that writes `CHANGELOG.md` without hand-edits. (3) Never open config unless this repo already disagrees with defaults.
- **Frustrations / anti-goals:** No init interview, no layout questions, no extra flags at release. A prompt he didn't ask for is a defect. Hand-editing `CHANGELOG.md` is out.
- **Design implications:** Defaults are the UI. `init` does not interview. `bundle` never prompts. Commands that write a file print the path they used. Help fits one screen.

## Alexandre — workspace maintainer

- **Context:** `mekanics/n8n-nodes-harvest`, pnpm + Turborepo. Changelog already lives at `apps/n8n-nodes-harvest/CHANGELOG.md`. He is still the only collaborator today; the team is future contributors who must not have to know that path. He wants one `logcraft bundle` from the repo root to version every package. This reopens the PRD non-goal of [monorepo / multi-package versioning](./PRD.md#non-goals).
- **Goals:** (1) One root command versions every package. (2) Nested canonical files stay where they are. (3) Convention lives in config so contributors never type a path.
- **Frustrations / anti-goals:** `cd apps/foo && logcraft bundle` N times at release. Contributors editing nested `CHANGELOG.md` by hand. One root changelog that mixes packages. Moving files so the tool is happy.
- **Design implications:** Home is the repo root, not `cd` into a package. Each package keeps its own changelog file where it already lives. Never merge them. Config teaches the team the paths; contributors only `gen`. `changelog_path` is one package's file — a workspace is N of those, not a different file format.
