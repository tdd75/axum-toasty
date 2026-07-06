---
name: commit
description: Commit and amend workflow for the axum-toasty Rust/Axum workspace. Use when Codex is explicitly asked to amend the current commit, run `make commit-amend`, fix lint or formatting failures blocking the amend, or keep retrying the commit-amend command until it succeeds.
---

# Commit

## Overview

Use this skill only when the user explicitly asks for commit/amend help. The required workflow in this repository is to run `make commit-amend`, inspect any failure output, make the smallest necessary fixes, and rerun `make commit-amend` until it succeeds or a real blocker is identified.

## Workflow

1. Confirm scope.
   - Use this skill only when the user clearly requests commit or amend behavior.
   - Read `AGENTS.md` before changing code or running repository workflows.
   - Do not switch to `git commit --amend` directly unless the user explicitly asks for that exact command.

2. Run the repository command first.
   - Start with `make commit-amend` from the repo root.
   - Treat the command output as the source of truth for what is blocking the amend.
   - Prefer fixing the actual failure surfaced by the command rather than pre-emptive cleanup.

3. Fix blockers in the narrowest way.
   - If `make commit-amend` fails on `cargo fmt`, `cargo clippy`, `make lint`, or related lint/style checks, make the smallest code or formatting change needed.
   - If the failure is a focused compile/test issue caused by the current change, repair that issue and rerun the command.
   - Do not refactor unrelated areas just to improve cleanliness.
   - Do not revert user changes you did not make.

4. Retry until resolved.
   - After each fix, rerun `make commit-amend`.
   - Continue the loop until the command succeeds.
   - If a later rerun exposes another direct lint or compile blocker in the same change, fix it and rerun again.

5. Stop only for real blockers.
   - If the command fails because of unrelated broken tests, missing environment, hooks requiring unavailable tools, merge conflicts, or ambiguous user-owned changes, explain the blocker clearly.
   - Report the exact failing command/check and why it cannot be resolved safely in the current turn.

## Guardrails

- Do not amend commits unless the user explicitly asked for commit/amend behavior.
- Prefer `make commit-amend` over raw git commands in this repository.
- Keep fixes minimal and directly tied to the failing lint/format/compile output.
- If the hook output shows multiple failures, handle them one by one in the order they block the command.
- Before finishing, confirm whether `make commit-amend` finally succeeded or what exact blocker remains.
