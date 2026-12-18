# Large-import graph UI recheck — 2026-12-18

## Handoff

- **Task / owner:** revalidate File → Open and pointer interaction on a production-shaped 100k-entity / 1m-link graph / Codex.
- **Baseline:** `4064aa98ac467d8698380903214e41faa0acf849` on `codex/screen-centrality-rank-retention-20261217`.
- **Scope:** optimized headless app interaction stress for navigator pan, pointer-anchored zoom, entity selection, and opening/rendering a large JSON case through the actual File menu.
- **Changed paths:** this report, `README.md`, and two raw release logs.

## Results

| Scenario | Result |
|---|---|
| Pointer pan / zoom / selection, generated 100k entities / 1m links | **PASS.** Navigator pan press/release: 2.065 / 1.718 ms; pointer-anchored zoom: 4.844 ms; selection press/release/settle: 0.765 / 0.774 / 2.036 ms. Entity selection succeeded. |
| File → Open, 455,593,839-byte JSON case, 100k entities / 1m links | **PASS.** Fixture SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; load completed in 19,447 ms while 655 loading UI frames rendered (maximum loading frame 0.770 ms). First complete canvas frame: 3.810 ms; geometry wait: 35 ms; community analysis: 16,037 ms; topology frame: 3.704 ms. |
| Temporary fixture cleanup | **PASS.** The isolated `arch-notebook-file-open-million-*` directory was absent after the test. |

The release tests exercise app UI state and CPU-side headless rendering. They do not measure physical GPU, compositor, presentation latency, or native desktop readability. Both cases are generated and fictional; this does not substitute for the unavailable Clinton mailbox corpus.

## Validation

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. Log SHA-256: `5a5c2ac09605a408a99911e0f8ca79eab1ae8ac00c20956eec8712c4596c5e70`. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. Log SHA-256: `24bf80121ca8b48bdc3303fdd4df0ec058b2e4f119fac0633cc3109ff4b1505a`. |
| `git diff --check` | **PASS** |

Raw results: [pointer-interaction log](large-chart-pointer-100k-1m-release-20261218.log) and [File → Open log](file-menu-open-100k-1m-release-20261218.log).

## Remaining acceptance

The 7,121-page Clinton email release and associated SQL case/database are not present in the mounted workspace. Native X11/Wayland display access and `/dev/dri` are also unavailable. Real-corpus graph QA and visual review on the user's desktop remain open.
