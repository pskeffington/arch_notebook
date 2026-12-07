# Exact-head File → Open 100k/1m verification — 2026-12-07

- **Source base:** `1c1509efd589b645ff1bbf31864e9698a8b9b503` on `codex/ui-00-chart-nested-conditions`; this follow-up strengthens the ignored test to render and measure every loading frame.
- **Command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture` — exit 0, 1 passed, 0 failed.
- **Flow:** Headless input clicked File → Open case…, selected the generated JSON file, confirmed Open, observed the loading overlay, then waited for the first dense overview.
- **Fixture:** Fictional, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. Test cleanup guard removes it.
- **Viewport:** 1000×650.
- **Measurements:** load worker 2,164 ms; initial loading frame 0 ms (millisecond timer; below 1 ms); 413 loading UI updates; maximum loading update 0.581249 ms; first canvas update 11.144453 ms; dense geometry wait 22 ms; first complete dense overview 11.559791 ms. The opt-in test enforces a 16.7 ms maximum for every measured loading update and the first complete overview CPU update.
- **Boundary:** Headless layout/input and CPU update timing; no native window, compositor presentation, or GPU claim.
- **Raw output:** [file-open stress log](artifacts/file-open-million-exact-head-20261207.log), SHA-256 `b1b056b2887fe6498d01c8cc91f8fb6f61c6036e13ee3d27466bba2661ca32c7`.

