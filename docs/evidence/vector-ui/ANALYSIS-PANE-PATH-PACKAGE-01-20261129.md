# Saved path package controls in narrow analysis pane — 2026-11-29

- **Task / owner:** Large-case graph UI QA and repair / Codex implementation session.
- **Repository / source:** `arch-notebook`, branch `codex/ui-00-chart-nested-conditions`, commit `2f808d73f00ff4ccd6b47519733b9c6c532957ce`.
- **Baseline:** `f4b42c6158d4d571055670a9f735894fc07d44f5`.
- **Scope:** Shortest-path save and import controls in the resizable chart analysis pane; 240 px minimum pane width; 10k/100k and Clinton release frame checks after the UI adjustment.

## Finding and repair

The saved-path name, JSON path, optional imported name, and import action shared fixed-width horizontal rows. At the minimum analysis-pane width, the optional-name control was not visible, and the path prompt was clipped. The fields now use the available pane width in a vertical stack. The optional name has an explicit label, the path prompt is shorter, and Save/Import actions wrap within the pane. The endpoint search field also uses the available pane width and keeps its full search criteria in hover help. The top-level release timings below were rerun on final source `2f808d7`; the Clinton topology pane comparison was rerun on the same source.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Parent layout regression | **FAIL reproduced** | On detached source `f4b42c6`, the injected headless test failed because the optional imported-name label/control was not visible at 240 px. Exit code 101; only the regression test was injected. |
| Candidate narrow-pane regression | **PASS** | `headless_saved_path_package_controls_fit_narrow_analysis_pane` verifies the package label, path hint, optional-name label, and Import button fit their clip, appear in sequence, and stack vertically. |
| Full Rust suite | **PASS** | Isolated candidate target, `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-uiqa-candidate-target cargo test --locked --offline`: 125 passed, 0 failed, 3 ignored. |
| Locked workspace check / formatting | **PASS** | `cargo check --workspace --locked --offline`, `cargo fmt --all -- --check`, and `git diff --check` exited 0. |
| Synthetic 10k/100k release overview | **PASS** | 2 warmups, 5 measurements per culling variant. Median frame construction 84.5 ms / 83.8 ms; CPU tessellation 1.26 ms / 1.24 ms; pick median 3.63 μs. Fixture hash `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`. |
| Clinton release overview | **PASS, aggregate only** | 2 warmups, 5 measurements per variant. Median frame construction 18.3 ms / 18.2 ms; tessellation 0.97 ms / 1.02 ms; pick median 2.87 μs. Fixture hash `6143c16d3f66964991f80184d6e2a4d165553bf9443ac3cb6bfbeea930fa255b`. |
| Clinton topology regression | **PASS** | 2 tests passed: 48 sampled groups, 47 contact pairs, 1,315 represented records; aggregate crossings 23→3. Topology-pane frame medians 18.2 ms shown / 17.6 ms hidden; tessellation 0.46 ms / 0.39 ms. |
| Optimized installed launcher | **PASS** | Build and installed executable SHA-256: `dec26a73adc3ac56f40f14867f1bf30345db22723f8313c866f076a936e602c2`. Isolated installer acceptance result PASS; report SHA-256 `f29fbbab6cfc368f7a97a8bfa93d820a16ec8b25cfced53be8a0dfc25fb4e62e`. Desktop and menu entries validate and compare byte-for-byte; installed SVG/PNG icons match repository assets. |
| Native screenshot / pointer review | **BLOCKED / not measured** | Wayland returns `Operation not permitted`; X11 cannot open `:0`; Spectacle aborts. The open notebook process was left running. The saved earlier desktop screenshot is not evidence for this source commit. |

## Reproduction

```sh
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-uiqa-candidate-target cargo test --locked --offline headless_saved_path_package_controls_fit_narrow_analysis_pane -- --nocapture
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-uiqa-candidate-target cargo test --locked --offline
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-uiqa-candidate-target cargo check --workspace --locked --offline
```

Release benchmark outputs are summarized in [the large-import artifact](artifacts/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json). The local raw logs are `/tmp/arch-notebook-10k-path-search-release.out`, `/tmp/arch-notebook-clinton-path-search-release.out`, and `/tmp/arch-notebook-clinton-path-search-topology.out`; the isolated installer report is `/tmp/LOCAL-INSTALL-23-path-search-acceptance.json`.
