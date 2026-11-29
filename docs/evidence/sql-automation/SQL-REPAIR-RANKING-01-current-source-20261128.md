# SQL-REPAIR-RANKING-01 — current-source schema repair suggestions

- Task / owner: SQL automation adaptation continuation / Codex implementation.
- Baseline commit: `3adf2901cfc0bd3e7c97e9ff6311f18ac9740aea`.
- Scope: extract SQL schema repair candidate ranking from the editor UI into a pure helper and cover noisy-schema cases. No query execution or persistence behavior changed.
- Changed paths: `src/main.rs`, `README.md`, this evidence note.

## Result

**PASS** — missing-column suggestions rank the explicitly qualified object first, omit objects whose schema inspection failed, deduplicate and cap suggestions; ambiguous-column guidance contains only exact usable matches; missing-table guidance suggests a nearby name. The UI continues to label matches as suggestions for analyst review and does not rewrite or run SQL.

## Commands

All commands ran in `/tmp/arch-notebook-remote-candidate`; build artifacts used `/tmp/arch-notebook-target`.

- `cargo fmt --all` — exit 0.
- `cargo fmt --all -- --check` — exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` — exit 0; 116 passed, 0 failed, 3 ignored.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` — exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` — exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` — exit 0; optimized build completed in 2m 17s.
- `git diff --check` — exit 0.

## Limits / next action

This regression covers candidate ranking, not interactive navigation or IBM Analyst's Notebook compatibility. The current installed binary was not updated from this source change. Next, synchronize the branch and use the recovery panel with an analyst-reviewed, Clinton-scale schema-drift fixture; keep source queries read-only and validate any edited SQL before capture.
