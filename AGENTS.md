---
created: 2026-08-10T17:50
updated: 2026-12-28T11:09
---
# Agent Guidelines

- Before making design or implementation decisions, read `design/initialdesign.md` and follow its direction.
- Keep MDLuma lightweight, fast to start, memory-conscious, simple, and minimal.
- Implement only viewer-related functionality unless external application integration is clearly useful.
- Target Windows 11/10 only. Cross-platform support (macOS/Linux) is out of scope; do not add platform abstraction layers or portability shims unless explicitly requested.
- Use Rust as the primary language. The default and only build target is `x86_64-pc-windows-msvc`.
- Render Markdown by converting it to HTML first. Use Comrak with GFM support for Markdown conversion.
- Use Sciter.js SDK for HTML rendering when implementing the application UI. Do not confuse it with older Sciter.TIS.
- For any Sciter-related work, including HTML, CSS, and JavaScript authoring, do NOT code by WebView/browser assumptions. Sciter differs significantly in event flow, scripting, DOM APIs, layout, styling, and window behaviors. Always verify against Sciter's own references before implementing or editing:
  - **Documentation**: `vendor/sciter-js-sdk-main/docs/md/` — Sciter's official docs on APIs, behaviors, and specifics.
  - **Samples**: `vendor/sciter-js-sdk-main/` — contains Sciter sample implementations. Refer to them for usage patterns.
  - **C/C++ headers**: `vendor/sciter-js-sdk-main/include/` — contains header files (`*.h`) where API definitions, constants, and structs are the authoritative source of truth.
- Before introducing or changing Sciter UI code, inspect the relevant docs and samples first, then implement to match Sciter's actual behavior.
- When looking up Sciter information, prefer this order: existing project design notes, Sciter SDK docs/samples/headers, official Sciter documentation pages with known valid URLs.
- Avoid speculative WebFetch requests to guessed Sciter forum or documentation URLs. If an official page is not known to exist, inspect the SDK headers instead.
- For UI work, consult `design/initial-image.png`, `design/sample-index.html`, and assets under `assets/` as needed.
- Develop incrementally. Prefer small, focused changes over broad rewrites.
- If Visual Studio build tools such as `nmake.exe` and `link.exe` are unavailable in `PATH`, run `Enter-Vs` to make PATH include the tools.
- If you need to use grep, use rg (ripgrep) instead.
- Before claiming a task is complete or a fix works, verify with fresh evidence: run `cargo check` / `cargo test` in the MSVC environment and cite the actual output.

## Code search policy
Before using grep, ripgrep, find, or broad file reads to understand the codebase, use CodeGraph. The project index lives in `.codegraph/` (local, gitignored) and auto-syncs on file changes.

Use CodeGraph for:
- finding implementations by meaning: `codegraph explore "<natural language query>"`
- locating symbols: `codegraph query "<symbol or name>"`
- understanding call paths: `codegraph callers <symbol>` / `codegraph callees <symbol>`
- change impact analysis: `codegraph impact <symbol>`
- gathering context for a task: `codegraph context "<task description>"`
- structure overview: `codegraph files`

The `vendor/` directory is not indexed (excluded via `.gitignore`).

Use `rg` only for exact string matching, or after CodeGraph has identified likely files.

## RTK
`rtk` is installed. For these shell commands, use `rtk` by simply prefixing the original command and keeping all arguments unchanged: `git`, `gh`, `aws`, `docker`, `rg`, `cargo`, `npm`, `npx`, `pip`, `go`.

If `rtk` itself causes the command to fail or behave incorrectly, rerun the same command without `rtk`.

Skip `rtk` only when raw output is explicitly needed or the user asks for the original command.

## Language
- Think in English; respond to the user in Japanese.
- Use English for source code comments and Git commit messages.
- OpenSpec artifacts under `openspec/` are written in Japanese (see `openspec/config.yaml`).

# Spec-Driven Development (OpenSpec)

This project uses OpenSpec for spec-driven development. Skills live in `.agents/skills/`; read `.agents/skills/openspec/SKILL.md` before doing any OpenSpec work.

## Paths
- Specs (current behavior): `openspec/specs/`
- Planned changes: `openspec/changes/<name>/` (proposal, spec deltas, design, tasks)
- Archived changes: `openspec/changes/archive/`
- Config: `openspec/config.yaml` (schema: `spec-driven`, artifact language: ja)

Commit `openspec/` and `.agents/` contents like any other source.

## Workflow
- Explore an idea before committing to it: `/openspec-explore`
- Create a complete change proposal: `/openspec-propose <change-name>`
- Revise an existing change's artifacts: `/openspec-update-change`
- Implement the tasks: `/openspec-apply-change`
- Verify the implementation against the change: `/openspec-verify-change` (expanded profile)
- Merge spec deltas without archiving: `/openspec-sync-specs`
- Finalize: `/openspec-archive-change` — updates main specs and moves the change to `openspec/changes/archive/`

If the current task matches an OpenSpec skill, invoke that skill instead of improvising.

## Legacy Kiro artifacts (historical reference only)
`.kiro/` contains specifications produced with the previous Kiro-based workflow (brief/requirements/design/tasks per feature). They are kept as historical literature:
- Do not update, extend, or regenerate anything under `.kiro/`.
- Do not treat them as active specifications; `openspec/` is the single source of truth for new work.
- Consult them when researching why a feature works the way it does.

<!-- CODEGRAPH_START -->
## CodeGraph

In repositories indexed by CodeGraph (a `.codegraph/` directory exists at the repo root), reach for it BEFORE grep/find or reading files when you need to understand or locate code:

- **MCP tool** (when available): `codegraph_codegraph_explore` answers most code questions in one call — the relevant symbols' verbatim source plus the call paths between them, including dynamic-dispatch hops grep can't follow. Name a file or symbol in the query to read its current line-numbered source. If it's listed but deferred, load it by name via tool search.
- **Shell** (always works): `codegraph explore "<symbol names or question>"` prints the same output.

If there is no `.codegraph/` directory, skip CodeGraph entirely — indexing is the user's decision.

OpenCode puts the MCP server's key in front of each tool's name, so it lists this tool as `codegraph_codegraph_explore` where other agents list `codegraph_explore`; if the server is registered under another key, that key replaces the first `codegraph_`.
<!-- CODEGRAPH_END -->
