# Exact-head File → Open 100k/1m verification — 2026-12-07

- **Candidate:** `bb47dea6324d02ce28223cddcb7b0273922eb9f5` on `codex/ui-00-chart-nested-conditions`.
- **Command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture` — exit 0, 1 passed, 0 failed.
- **Flow:** Headless input clicked File → Open case…, selected the generated JSON file, confirmed Open, observed the loading overlay, then waited for the first dense overview.
- **Fixture:** Fictional, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. Test cleanup guard removes it.
- **Viewport:** 1000×650.
- **Measurements:** load worker 2,009 ms; loading frame 0 ms (millisecond timer; below 1 ms); first canvas update 12.520801 ms; dense geometry wait 21 ms; first complete dense overview 10.280654 ms. The opt-in test enforces a 16.7 ms maximum for the first complete overview CPU update.
- **Boundary:** Headless layout/input and CPU update timing; no native window, compositor presentation, or GPU claim.
- **Raw output:** [file-open stress log](artifacts/file-open-million-exact-head-20261207.log), SHA-256 `a8d1083cf3ad2d96622ffd9bf068e7b254c10685fe38d3709cbf4200828c51d9`.

