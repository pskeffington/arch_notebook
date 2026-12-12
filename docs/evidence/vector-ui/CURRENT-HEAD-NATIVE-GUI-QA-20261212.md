# Current-head native GUI QA package and launch — 2026-12-12

## Result

**Package build PASS; preflight PASS with host networking; native window launch BLOCKED.** The bundle contains the release application and fictional community-review case. The local compositor could not be reached from the runner's bubblewrap process, so no manual visual review or screenshot was completed.

- **Source:** `9b19d70de4d632286eb49a7a08937661b57f3b4c`, branch `codex/ui-00-chart-nested-conditions`.
- **Package command:** `tools/gui-qa/package.sh`.
- **Helper checks:** **PASS**, 17 Python tests; Qwen privacy self-tests passed without a network request.
- **Debug Rust suite:** **PASS**, 221 passed, 0 failed, 19 ignored, 78.54 s. This included the 1m-record Connections virtualization and 50k/500k load tests. The GraphML truncated-import timing assertion now applies only in optimized builds; correctness and preservation checks remain active in debug.
- **Release app build:** **PASS**. Existing dead-code warnings remain for unused dense-overview fields and helpers.
- **Optimized Rust suite after the GraphML gate change:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` — **PASS**, exit 0; 221 passed, 0 failed, 19 ignored, 25.91 s. The GraphML 16.7 ms threshold remains enabled in the optimized test build.
- **Bundle:** `/tmp/arch-notebook-gui-qa-9b19d70de4d6.tar.gz`; SHA-256 `9d49a194b073a91a51d0c3771b17c8794f3fe0ce19452522dc0c466499cc7a0a`. Archive checksum and package fixture digests passed.
- **Preflight:** **PASS** with `--allow-app-network`; package manifest, source cleanliness, application version, binary and fixture digests all passed. Bubblewrap's network-isolation probe is unavailable in this container (`Failed to create NETLINK_ROUTE socket: Operation not permitted`), so the review launch used the helper's explicit trusted-app host-network mode. No app network request was made. See the [preflight report](artifacts/GUI-QA-PREFLIGHT-ALLOW-NET-20261212.json), SHA-256 `3354b558cc70faf9aa5ee2ad8579a8ad950c745aec96718bf077a83a478c1628`.
- **X11 launch:** **BLOCKED**; report `/tmp/arch-notebook-community-review-run-9b19d70de4d6/run-report.json`, error `XOpenDisplayFailed`. See the [captured report](artifacts/GUI-QA-X11-LAUNCH-BLOCKED-20261212.json), SHA-256 `ffee601adf87022be3a0433b227d0d36ae2e15871400d4dce3208ebf4195f4ea`.
- **Wayland launch:** **FAIL** at startup; report `/tmp/arch-notebook-community-review-run-9b19d70de4d6-wayland/run-report.json`, error `NoCompositor` from the bubblewrap process. A host `wayland-info` query works, but the app cannot use the compositor through this sandbox. See the [captured report](artifacts/GUI-QA-WAYLAND-LAUNCH-FAILED-20261212.json), SHA-256 `170001e21692caa2fd1e9f49d012cc033e557d1b69bb47eead7def20e803e243`.
- **Manual visual review:** **NOT COMPLETED**. No screenshot or claim of visible UI acceptance is recorded.

## Follow-up

Repeat launch from a desktop environment where the QA bubblewrap process can bind the active compositor. Keep the local community fixture and isolated XDG directories; then complete the graph exploration, edge direction, member drill-down, and findings-packet checklist in `tools/gui-qa/review-checklist.md`.
