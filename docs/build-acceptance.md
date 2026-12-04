Warning: truncated output (original token count: 43391)
Total output lines: 1394

# Local build acceptance record

## Community analysis and dense overview responsiveness — 2026-12-04

Worker-backed community detection and Refresh keep chart updates available during analysis, with stale chart/revision results discarded. Dense overview mode spatially aggregates visible entity marks: the native 10k-entity case reported 338 marks while preserving individual entities for selection and detail. Exact-source offline suite passes (151 passed, 0 failed, 3 ignored); check, formatting, focused dense-marker, worker-frame, and compact-window toolbar regressions pass. The toolbar regression fails on the old layout and passes after the fix. Exact-candidate sandbox desktop review at 1280×720 passed Fit All, status-row visibility, long-route selection, zoom/navigation, and G3 arrange/restore against the fictional 8-entity correctness fixture; source, fixture, and sandbox binary hashes are recorded in [community analysis and dense overview QA](evidence/vector-ui/COMMUNITY-ANALYSIS-WORKER-QA-01-20261204.md). Native topology/detection screenshots from the prior source and exact-candidate observations are distinguished in that evidence. The host optimized Linux build passes; binary SHA-256 is `47028e4992c728d7498dc9b2e07ff844620d6cfaf3ece29780ade5145b92ec4d` (version 0.1.0). Exact-source 10k/100k optimized UI benchmark (30 samples after 5 warmups) measures 20.29/19.86 ms median full-app frame construction and 0.504/0.502 ms median egui tessellation with/without culling; p95 frame construction is 21.07/22.07 ms. This is CPU-only and does not establish GPU or displayed frame rate. Raw report: [10k/100k chart benchmark](evidence/vector-ui/artifacts/CHART-UI-BENCH-10K-20261204.json). The retained Clinton rerun is **BLOCKED** because its mounted case file is not visible in this runtime. GPU/compositor timing remains unmeasured.

## Current large-scale chart UI rerun — 2026-12-04

On source `7b25b111ace2381d48ce2df683b81e5bbfd69d29`, the complete offline suite passes (148 passed, 0 failed, 3 ignored), including deterministic cancellation during a 10k-link shortest-path adjacency scan, 10k-entity/100k-link routing, 100k-link hub and record inspection, and deep topology virtualization. A regenerated synthetic 10k/100k chart matches the retained fixture SHA-256; the optimized headless full-app benchmark measured 22.24–22.40 ms median frame construction and 0.67 ms median egui CPU tessellation across paired variants. This excludes GPU, compositor, presentation, and input latency. Native pointer/visual acceptance and the retained Clinton-case rerun remain blocked in this session. See [current scale rerun evidence](evidence/vector-ui/LARGE-CHART-CURRENT-01-20261204.md).

## Deep topology summary follow-up — 2026-11-29

Large-scale review found the hop summary rescanned every contact group for every hop and constructed all rows on every repaint. Summary totals now compute once with cached topology analysis, and the 190 px pane virtualizes visible rows. The production topology action now runs on a worker thread; the chart renders during a 10,000-entity deep-chain analysis, and chart/data/selection changes discard stale results. The 50,000-group helper and 10,000-row viewport regressions pass; retained Clinton corpus topology and production-pane tests pass (2/2); the full suite passes with 131 passed, 0 failed, 3 ignored. The initial `/tmp` capacity failure was resolved by directing test temporary files to `/home/sysadmin/.cache/arch-notebook-test-tmp`. Native pointer/scroll review, GPU/compositor timing, exact-head CI, and IBM validation remain open. See [scale QA evidence](evidence/vector-ui/PROXIMITY-HOP-SUMMARY-SCALE-01-20261129.md) and [current Clinton topology evidence](evidence/vector-ui/PROXIMITY-MAP-CLINTON-UI-01-linux.md).

The async topology candidate was rebuilt and installed into the current-user launcher. Isolated installer acceptance, menu/Desktop equality, desktop-file validation, installed executable hash, icon assets, automation helper, MIME definition, and version output all pass. X11 lists the app window on the fictional correctness fixture at 1440×900. Screenshot capture and pointer injection failed in this sandbox, so topology-pane visual/input review remains open; GPU/compositor timing is unmeasured. See [launcher acceptance](evidence/deployment/LOCAL-INSTALL-26-async-topology-20261129.md).

## Large import and topology QA — 2026-11-29

The candidate fixes clipped long entity names, bounds dense overview rendering to 24 routes, virtualizes and caches chart entity ordering, limits overview lane geometry to the visible sample, and adds conservative route-bounds filtering to pointer picking. The full Rust suite passes (122 passed, 0 failed, 3 ignored), and both retained Clinton topology tests pass. Optimized release-profile full-app benchmarks measure 84.35 ms median frame construction on the dense 10k/100k case and 30.40 ms on the disconnected 10k/20k case; a connected 10k/30k high-degree hub case measures 35.97 ms. CPU tessellation is about 1.1–1.2 ms. Dense pointer scan median is 22.76 ms with 2,492 candidates preserved; the hub click scan is 5.44 ms with 644 candidates preserved. These exclude GPU/compositor/input latency and do not prove 60 FPS. A stress test exposed full 100k route rendering at 2× zoom; progressive sampling fixes it (86 ms construction / 1.1 ms tessellation at 2×, and 80 ms / 1.1 ms at the 600-route 5× cap). The current-source native input review remains blocked because Wayland reports `Connection(NoCompositor)` and D-Bus is inaccessible; exact-head CI and IBM validation remain open. See [large-scale QA evidence](evidence/vector-ui/LARGE-IMPORT-TOPOLOGY-QA-01-20261129.md) and the [sanitized release benchmark](evidence/vector-ui/artifacts/LARGE-IMPORT-10K-release-ui-bench-20261129.json).

## First-release documentation preparation — 2026-11-29

Prepared the first-release walkthrough and unapproved release-notes draft on the synchronized feature branch, starting from `f3a0b43e9a41b3d5a4e027d7f2eccce43650a3c4`.

| Gate | Result | Evidence |
| --- | --- | --- |
| Manifest and lockfile version | PASS | `cargo metadata --locked --no-deps --format-version 1` confirmed `arch-notebook` version `0.1.0`; the checked-in `Cargo.lock` package record matches. |
| Linux/macOS packaging script syntax | PASS | `bash -n scripts/install-linux-user.sh scripts/install-linux-automation.sh scripts/install-macos-automation.sh scripts/run-macos-automation.sh scripts/package-macos.sh`: exit 0. |
| Arch package metadata | PASS | `(cd packaging/arch && makepkg --printsrcinfo)`: exit 0; package base `arch-notebook-git`, supported architecture metadata present. |
| Documentation links, anchors and whitespace | PASS | Local Markdown link/anchor checker and `git diff --check`: exit 0. |
| Release notes and first-release status | PREPARED · NOT APPROVED | `RELEASE_NOTES_0.1.0.md` is explicitly marked draft; remote version/tag/release lookup failed because GitHub DNS was unavailable. |
| Product Rust tests and hosted exact-candidate CI | NOT RERUN / BLOCKED | This documentation-only update does not change product sources. The previous source-bound test/build results are recorded above; current exact-candidate CI still requires the PR/main/tag path in the [first-release walkthrough](first-release-walkthrough.md). |

No tag, draft release, publication, installation, or deployment was performed. Current release disposition remains **BLOCKED** until remote state, exact-candidate CI, independent reviews, and signed owner approval are recorded.

## Current-branch launch readiness — 2026-11-29

The product candidate is source `e27133d0df34e426ebbc91d12052c3a8b5ab9386`; the latest branch commit at this checkpoint is documentation-only `5d8d9582142f0562c9a4edc5228e2906f4a156b6`. Version remains `0.1.0`. Local build and repository hygiene gates pass, while exact-candidate hosted CI and release gates remain open.

| Gate | Result | Evidence |
| --- | --- | --- |
| Rust unit suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: 119 passed, 0 failed, 3 ignored. |
| Formatting and workspace check | PASS | `cargo fmt --all -- --check` and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`: exit 0. |
| Debug and optimized release builds | PASS | Locked offline builds exited 0. Optimized Linux binary SHA-256: `8d5734c80ae8138c8f948952a48dca52efc70a128fdb0ad5650210d205addd1a`. |
| Packaging script syntax and whitespace | PASS | `bash -n` on the Linux/macOS installer and package scripts and `git diff --check`: exit 0. |
| SQL automation and latest-run scalar-ID handoff | PASS | [IBM-SERIES-IMPORT-SCALAR-IDS-01](evidence/sql-automation/IBM-SERIES-IMPORT-SCALAR-IDS-01-20261129.md): fictional four-row export, latest successful run selection, populated endpoint IDs, unchanged case. |
| Worktree | PASS | No tracked or untracked changes; ignored `target/` build cache retained. |
| Exact-candidate hosted Linux/ARM64/macOS/Arch CI | BLOCKED | GitHub API/remote checks could not resolve `github.com` / `api.github.com`; the historical CI runs cited elsewhere target earlier commits. |
| Integration into `main`, native interaction, IBM schema/application validation | NOT TESTED | These gates require remote/host/vendor environments not available in this local build pass. |
| Tag, publication, macOS signing/notarization | NOT PERFORMED | Requires exact-candidate CI and explicit release-owner approval. |

This record is a local launch-readiness checkpoint, not release approval. The remaining gates and handoff are listed in [RELEASING.md](../RELEASING.md#010-launch-readiness-checkpoint--2026-11-29).

## Synchronized installed build — source c653f31 — 2026-11-28

Rebuilt the current product branch and checked the installed current-user app. Product sources from `src`, `crates`, `assets`, `packaging`, and `scripts` are unchanged from `c653f31`; newer branch commits through `dac7300` contain documentation only. The release artifact and installed executable have the same digest, so the desktop launcher is synchronized with the branch's current product code.

| Gate | Result | Evidence |
| --- | --- | --- |
| Locked offline optimized build | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` exited 0. |
| Installed binary matches rebuilt release | PASS | Both SHA-256 `46596680af31ba1d92314426e6fd69feb7179a9d8489038cbcca1ee48ac42c1a`; installed `--version --json` reports 0.1.0. |
| Isolated current-user install and launcher/icon sync | PASS | `scripts/test-linux-user-install-acceptance.py` exited 0; menu/Desktop launchers match and pass `desktop-file-validate`; SVG, PNG, MIME definition, and SQL helper match package sources. |
| Product-source synchronization check | PASS | `git diff --quiet c653f31 HEAD -- src crates assets packaging scripts` exited 0. |
| Native IBM parity and live scheduler dispatch | NOT TESTED | This build/install acceptance does not validate IBM behavior or live timer execution. |

Full command output and isolated acceptance report: [SYNCED-HEAD-01](evidence/deployment/SYNCED-HEAD-01-current-branch-linux-20261128.md). The generated JSON report is under `/tmp` and is not a tracked user-data artifact.

## IBM Series Import handoff for scheduled SQL captures — 2026-11-28

Documented how to send Arch Notebook's refreshed per-job SQL CSVs through IBM i2 Analyst's Notebook's saved import specification and Series Import utility. This is a documented interoperability path; no IBM application import was run.

| Gate | Result | Evidence |
| --- | --- | --- |
| Export naming, CSV field contract, scheduled refresh behavior | PASS · source inspection | `src/main.rs`: `sql_chart_csv_path_for_job`, `write_sql_snapshot_chart_csv`; `docs/automation.md` describes atomic replacement and per-job refresh. |
| IBM import workflow and Series Import flags | PASS · official documentation reviewed | IBM Series Import supports `-b`, `-i`, and `-c`; `.oimp` specs require the extension. `.ximp` and `.oimp` remain distinct. |
| Operator handoff instructions and limits | PASS | [Automated SQL ingestion](automation.md#handoff-to-ibm-i2-analysts-notebook) includes reusable Windows command pattern, stable export filename, spec guidance, and review caveat. |
| IBM installation, native import result, and field mapping | NOT TESTED | No IBM Analyst's Notebook or i2 Analyze runtime was available; exporters and documentation do not prove application acceptance. |
| Diff whitespace check | PASS | `git diff --check` exited 0. |

Detailed source and references: [IBM Series Import handoff evidence](evidence/sql-automation/IBM-SERIES-IMPORT-HANDOFF-01-20261128.md).

## Current-user Linux deployment — 2026-11-28

The optimized candidate from product source `c653f31` is installed under the current user's launcher. The application-menu entry and Desktop shortcut are synchronized; installed binary, deployment SVG/PNG, case MIME definition, and SQL helper match their build/source assets. This is not a public release and native pointer review was not performed.

| Gate | Result | Evidence |
| --- | --- | --- |
| Current-user install | PASS | `scripts/install-linux-user.sh /tmp/arch-notebook-linux-x86_64`: exit 0. |
| Installed binary and app version | PASS | Launcher SHA-256 `46596680af31ba1d92314426e6fd69feb7179a9d8489038cbcca1ee48ac42c1a`; `--version --json` reports version 0.1.0. |
| Desktop launchers | PASS | Menu and Desktop entries compare byte-for-byte; both pass `desktop-file-validate`. |
| SVG/PNG graphics | PASS | Both installed icon hashes match repository assets; see [LOCAL-INSTALL-15](evidence/deployment/LOCAL-INSTALL-15-scheduled-run-navigation-linux.md). |
| MIME and SQL helper | PASS | Installed file hashes match repository sources. |
| Native interaction / IBM visual parity | NOT TESTED | Install checks do not establish GUI launch or interactive acceptance. |

## External scheduled SQL run review navigation — 2026-11-28

The desktop checks the active case file's size and modification time once per second. When it detects a changed signature, it reads the file, compares contents with the last synchronized baseline, and detects scheduled SQL run IDs that were not in the open case. It does not replace in-memory data automatically. Explicit reload preserves the unsaved-change confirmation; after a successful reload with a new scheduled run, the notebook opens Automation history filtered to that run UUID. The atomic-save conflict guard prevents stale in-memory data from overwriting the external update.

| Gate | Result | Evidence |
| --- | --- | --- |
| External update detection and UI regression | PASS | `external_case_update_is_detected_and_offered_without_replacing_memory` verifies the reload action appears without replacing memory, then adds a scheduled run externally and confirms explicit reload opens Automation filtered to the exact new run. |
| Existing unsaved-reload confirmation | PASS | `quick_case_actions_keep_the_unsaved_change_confirmation` continues to cover the discard-confirmation path. |
| Focused external update and run routing test | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline external_case_update_is_detected_and_offered_without_replacing_memory`: 1 passed. |
| Full Rust suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: 110 passed, 0 failed, 3 ignored. |
| Locked workspace check | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`: exit 0. |
| Debug build | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline`: exit 0. |
| Optimized release build | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline`: exit 0 in 2m11s; SHA-256 `46596680af31ba1d92314426e6fd69feb7179a9d8489038cbcca1ee48ac42c1a`. |
| Formatting and diff validation | PASS | `cargo fmt --all -- --check`: exit 0; `git diff --check`: exit 0. |
| Primary Clinton corpus QA | PASS | Current source `c653f31` passed query-only preflight and replay: 6,173 rows, zero skipped rows and deltas; the redacted packet renders all 2,813 entities with no clipped labels; source inputs unchanged. Aggregate report: [CLINTON-CORPUS-QA-c653f31](evidence/sql-automation/CLINTON-CORPUS-QA-c653f31-20261128.md). |
| Live systemd timer / SQL capture | NOT TESTED | This test covers external file replacement and safe UI signaling, not actual host timer dispatch. |

## Quick Open keyboard navigation and chart destinations — 2026-11-28

Quick Open supports multiword search across labels and keywords, arrow-key selection with a visible active row, Enter activation, a bounded scroll area that reveals the active match, and direct destinations for named chart tabs, saved SQL captures, and automation runs. Selecting a capture or run only changes the review destination and filters; it does not rerun SQL or create a snapshot.

| Gate | Result | Evidence |
| --- | --- | --- |
| Multiword search | PASS | `quick_command_search_matches_labels_and_keywords_case_insensitively` verifies all terms must match across label and keywords. |
| Keyboard run selection | PASS | `quick_open_reviews_failed_automation_run_by_exact_run_id` uses Down and Enter to select the second of two matching runs and confirms exact run filtering. |
| Named chart destination | PASS | `quick_open_opens_named_chart_tab_by_title` searches from Data workspace and opens the matching chart tab. |
| Locked workspace check and full Rust suite | PASS | `cargo check --locked --offline`: exit 0; `cargo test --locked --offline`: 109 passed, 0 failed, 3 ignored. |
| Formatting and diff validation | PASS | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Native pointer and IBM parity review | NOT RUN | Headless interaction does not establish native feel or Analyst's Notebook parity. |

## Quick Open automation run navigation — 2026-11-28

Quick Open now lists saved SQL automation outcomes by job, finish time, and pass/fail state. Selecting a run opens Automation history filtered to that exact run UUID and clears unrelated filters so the result is visible. This is a navigation action and does not rerun SQL or create a snapshot.

| Gate | Result | Evidence |
| --- | --- | --- |
| Headless failed-run navigation regression | PASS | `quick_open_reviews_failed_automation_run_by_exact_run_id` verifies discovery of a failed scheduled run, exact UUID filter, cleared conflicting filters, and no snapshot creation. |
| Locked workspace check and full Rust suite | PASS | `cargo check --locked --offline`: exit 0; `cargo test --locked --offline`: 108 passed, 0 failed, 3 ignored. |
| Formatting and diff validation | PASS | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Native UI and live scheduled execution | NOT TESTED | Headless dispatch does not establish native interaction or host timer operation. |

## Quick Open SQL capture navigation — 2026-11-28

Quick Open now lists saved SQL captures by series and capture time. Selecting a capture opens SQL Review at that saved snapshot and switches to its destination chart when that chart is present. Navigation does not rerun the SQL query or alter chart records.

| Gate | Result | Evidence |
| --- | --- | --- |
| Headless capture navigation regression | PASS | `quick_open_reviews_sql_capture_without_running_query_or_mutating_chart` verifies command discovery, cross-chart navigation, selected snapshot identity, and unchanged entities, links, captures, and validation state. |
| Locked workspace check and full Rust suite | PASS | `cargo check --locked --offline`: exit 0; `cargo test --locked --offline`: 107 passed, 0 failed, 3 ignored. |
| Formatting and diff validation | PASS | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Native pointer review and IBM navigation parity | NOT RUN | Headless command dispatch does not establish native visual/input acceptance or IBM compatibility. |

## SQL schedule dispatch status summary — 2026-11-28

The Automation schedule result now presents timer state and last/next dispatch times together, while retaining the complete helper output for diagnostics. Missing or unavailable dispatch data is shown explicitly as “not recorded” or “not scheduled”; this status describes timer dispatch only and does not imply a successful SQL capture.

| Gate | Result | Evidence |
| --- | --- | --- |
| Schedule status parser regression | PASS | `schedule_status_summary_distinguishes_dispatch_times_and_unavailable_values` covers active timers, systemd manager status unavailable, legacy schedule status, missing dispatch fields, and non-status output. |
| Locked workspace check and full Rust suite | PASS | `cargo check --locked --offline`: exit 0; `cargo test --locked --offline`: 106 passed, 0 failed, 3 ignored. |
| Formatting and diff validation | PASS | `cargo fmt --all` and `git diff --check`: exit 0. |
| Live timer dispatch and SQL capture correlation | NOT TESTED | This change presents existing timer metadata; scheduler harness evidence remains stub-scoped and does not establish live host timer execution. |
| Native IBM navigation comparison | NOT RUN | No Analyst's Notebook application was available for direct comparison. |

## Quick Open import busy-state protection — 2026-11-28

Quick Open now disables saved-source reinspect commands while any CSV/TSV, ANX, or XSLT import worker is active. The action method also rejects a busy request before changing the selected source or pending design, preventing a later inspection result from applying the wrong mapping.

| Gate | Result | Evidence |
| --- | --- | --- |
| Busy-state regression | PASS | `reinspect_saved_import_design_does_not_change_state_while_import_is_busy` confirms the original import path, queued design, and active worker remain unchanged. |
| Quick Open success path | PASS | `quick_open_reinspects_saved_import_design_without_importing_chart_data` continues to verify background inspection and mapping review without chart data changes. |
| Locked workspace check and full Rust suite | PASS | `cargo check --workspace --locked`: exit 0; `cargo test --workspace --locked`: 105 passed, 0 failed, 3 ignored. |
| Format and diff validation | PASS | `cargo fmt --all` and `git diff --check`: exit 0. |
| Release, installer, and corpus QA | NOT RUN | This focused UI guard does not change the installed binary; prior evidence remains tied to its recorded candidate commit. |
| Native pointer review and IBM navigation parity | NOT RUN | Headless tests do not establish native desktop feel or IBM compatibility. |

## Quick Open saved import designs — 2026-11-28

Saved import designs that remember a source file are now searchable in Quick Open as **Reinspect import · <design name>**. Selecting the command uses the existing asynchronous CSV/TSV inspector and mapping review; it does not add chart data. The Import menu shortcut remains available.

| Gate | Result | Evidence |
| --- | --- | --- |
| Quick Open headless dispatch and background inspection regression | PASS | `quick_open_reinspects_saved_import_design_without_importing_chart_data`: command discovery and selection pass; the mapping wizard opens after inspection and entity/link counts remain unchanged. |
| Full Rust suite | PASS | 104 passed, 0 failed, 3 ignored. |
| Formatting, locked offline workspace check, and diff validation | PASS | All exited 0. |
| Optimized release build | PASS | `TMPDIR=/home/sysadmin/.cache/arch-notebook-build-tmp CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --workspace --locked --offline`, exit 0; SHA-256 `5c92cf1023cd194c5f6ba03ec99d7fae75523624dfee9c79e384f285a30cc6fd`. |
| Installer and current-user install | PASS | Launcher, shortcut, icons, MIME definition, SQL helper, and installed executable verified; installe…31391 tokens truncated…y | PASS | [SQL-AUTO-11](evidence/sql-automation/SQL-AUTO-11-current-installed-release-20261128.md); [aggregate JSON](evidence/sql-automation/artifacts/SQL-AUTO-11-current-installed-release-20261128.json), SHA-256 `a348b239e8e67481e819724a2da908e4a6944fac0efb2ac8cc51f655c5a02713`. |
| 7,121-row joined-header workload | PASS | 7,121 records captured, 1,500 endpoint entities, 0 skipped. [Aggregate JSON](evidence/sql-automation/artifacts/SQL-SCALE-02-current-installed-release-20261128.json), SHA-256 `1c6dfde1f7a252238cc1abed3be279eb2897cb59322c838acc762bee9a0d04ea`. |
| Five-cadence Linux scheduler harness | PASS, stub-scoped | Dynamic window, generated invocation, status variants, and case isolation passed. [Aggregate JSON](evidence/sql-automation/artifacts/SQL-SCHED-11-current-installed-release-20261128.json), SHA-256 `481da061d8e5cb94e8e0ec796b4c97e28d544cc9c6e3be6b95c93a3079d7645c`. |
| Live systemd dispatch and reboot recovery | NOT TESTED | No live timer delivery was observed. |

## Current-user Quick open release installation — 2026-11-28

The optimized release containing searchable Open case and New case actions is installed for the current Linux user. Release build, isolated installer acceptance, installed executable hash, matching desktop launchers, icon assets, MIME definition, and SQL helper all pass. Native display interaction and IBM validation remain open. Exact hashes and commands: [LOCAL-INSTALL-13](evidence/deployment/LOCAL-INSTALL-13-linux.md).

## Political-record PDF text-layer inventory — 2026-11-28

A read-only Poppler diagnostic succeeded on all 13 staged PDFs. It emitted 5,579,267 bytes and 2,560 nonempty form-feed-delimited text segments; the combined 2,842 segments do not align to the 2,850 pages reported by `pdfinfo` (the Mark Foley report yields 23 segments for 31 pages). No extracted text was persisted. This is not TRANS processing, page-complete extraction, email completeness, or Qwen analysis. Accepted Eagle-Eye `main` has an optional local visual backend with a 10-page default cap, but it emits bounded notice-specific observations and requires optional Python modules absent from this host; the pointer-only page worker still requires a separately approved page manifest. TRANS `main` retains its `ocr_stub`, so the political-record handoff remains blocked. See [text-layer inventory](evidence/political-email-text-layer-inventory-2026-11-28.md) and [pipeline follow-up](evidence/political-email-pdf-processing-followup-2026-11-28.md).

## Current installed-release Clinton corpus QA — 2026-11-28

The current per-user Rust release (SHA-256 `8381bd57…4b62ed27`) passes the primary Clinton case's read-only SQL preflight and saved-run replay: 6,173 records, zero skipped, zero deltas. Its default-redacted packet covers all 2,813 entities, keeps every label inside the SVG viewport, and preserves private output modes. PDF extraction completeness, Qwen analysis, and human review are separate and remain unestablished. Full source hashes, output digest, command, and counts: [CLINTON-CORPUS-QA-04](evidence/sql-automation/CLINTON-CORPUS-QA-04-installed-release-current.md).


## Recent political email and messaging-record case acquisition — 2026-11-28

A separate local QA package now contains ten official NARA case-letter PDFs (21 pages) about email, messaging, and federal-record retention, with one 2020 comparator. It includes active allegations and one resolved negative/control case; case status is stated as listed by NARA, not as a criminal conclusion. PDF inventory, text-layer diagnostic, and checksums pass. The USDA index/PDF ID mismatch is flagged. No PDFs or extracted full text entered Git.

| Gate | Result | Evidence |
| --- | --- | --- |
| Acquisition, `pdfinfo`, text-layer diagnostic, SHA-256 | PASS | [political email/messaging acquisition QA](evidence/political-email-messaging-case-acquisition-20261128.md) |
| TRANS transcription and Eagle-Eye page evidence | BLOCKED | The accepted raw-PDF processing executables are unavailable; see [political records ingestion and notebook QA](evidence/political-records-qa-20261128.md). |
| Existing ten-document Qwen batch | PASS, bounded | 10/10 Qwen 3.5 9B responses completed; 5 quote-traceable candidate outputs were retained, 4 quote mismatches and 1 truncated response were held out. All remain human-review-required. See [OLLAMA-DOCS-01](evidence/OLLAMA-DOCS-01-political-records-20261128.md) and its linked validation/candidate artifacts. |
| Fresh Ollama inference rerun | BLOCKED | Local endpoint unavailable; `ollama serve` cannot bind `127.0.0.1:11434` in this session (`Operation not permitted`). Original completed artifacts do not retain the endpoint request or server invocation log. |
| Arch Notebook raw-PDF ingestion | NOT RUN | Current product does not ingest raw PDFs. |

Source PDFs remain local under `/home/sysadmin/TRANSCRIBE-QA/political-email-cases-2026-11-28/recent-record-cases/`; they are not committed or copied to the archive share. The Clinton SQLite QA remains a separate workflow.


## Political records ingestion and Arch Notebook presentation QA — 2026-11-28

The prior acquisition status is superseded: TRANS processing, constrained Qwen inference, and a candidate-only Arch Notebook handoff have now been exercised over ten public NARA case letters. All ten TRANS candidates attached to source entities with human review required; the notebook exported ten isolates and zero relationships. Qwen structure and source quote checks admitted five candidate outputs for presentation, held out four quote-mismatch outputs and one truncated response, and did not import model-suggested links. A fresh Qwen rerun is blocked by local Ollama endpoint unavailability. This does not validate the Clinton corpus path, IBM interoperability, semantic accuracy, or human approval. Full evidence and limits: [political records ingestion and notebook QA](evidence/political-records-qa-20261128.md).

## Most connected contact-map action layout — 2026-11-28

The native 1440×900 chart review showed the ranked `Map contacts · <name>` control clipping against the analysis-pane edge and obscuring long entity labels. The action is now compact, labels reserve space for the action/count, and full entity labels remain available on hover. Full Rust suite (81 passed, 0 failed, 3 ignored), locked offline check/debug/release builds, formatting, isolated launcher/icon/MIME acceptance, current-user installation, and installed-release SQL automation harness pass. Before/after screenshots show the default-width native render; the 240 px minimum-width check is headless and passes. Pointer interaction and the narrow-width native screenshot remain open. See [ANALYSIS-MAP-CONTACTS-01](evidence/vector-ui/ANALYSIS-MAP-CONTACTS-01-20261128.md). This does not establish IBM visual or schema compatibility.

## Linux SQL timer dispatch status — 2026-11-28

The Linux per-case **Check schedule** output now reports systemd's last timer dispatch and next dispatch time when available. The output explicitly distinguishes a timer dispatch from SQL job success; the Automation guide directs analysts to batch history for capture outcomes.

| Gate | Result | Evidence |
| --- | --- | --- |
| Shell/Python syntax and diff check | PASS | `bash -n scripts/install-linux-automation.sh`, `python3 -m py_compile scripts/test-linux-sql-scheduler-acceptance.py`, and `git diff --check` exited 0. |
| Linux schedule and SQL harness | PASS, stub-scoped | Five cadences, calendar parsing, query preflight, generated service invocation, SQL snapshot, CSV export, failure handling, case isolation, and last/next timer-status output passed. The synthetic `systemctl` stub does not establish live timer delivery. |
| Current-user helper synchronization | PASS | Installed automation helper hash matches the repository script; prior helper retained for rollback. See [SQL-SCHED-10](evidence/sql-automation/SQL-SCHED-10-timer-status-linux.md). |
| Live user-manager dispatch | BLOCKED | User-systemd bus access is denied in this sandbox; no timer was installed or fired. |
| IBM compatibility | NOT TESTED | No IBM app or schema was involved. |

Exact command, runner binary hash, and JSON digest: [SQL-SCHED-10](evidence/sql-automation/SQL-SCHED-10-timer-status-linux.md).

## Trusted XML/XSLT adaptation into ANX — 2026-11-28

The command-line importer can now run a trusted XSLT stylesheet over XML and import the transformed document through Arch Notebook's existing strict ANX parser. This supports organization-specific XML mappings while keeping transformation and case persistence explicit in scripts.

| Gate | Result | Evidence |
| --- | --- | --- |
| Formatting, diff, offline Rust suite | PASS | Formatting and diff checks exited 0; 81 tests passed, 0 failed, 3 ignored. |
| Locked offline check and debug/release builds | PASS | All exited 0. Debug binary SHA-256 `c463117b92e774dfd2d7e019db4fd026bee04d473b91aadafa2c479a75a62748`; release binary SHA-256 `f5ff73d6676c565499a39b879dbb245a0e5813acbe217ec1430550ee60a39196`. |
| XSLT import harness on debug and release | PASS | Both imported 8 entities and 8 relationships; UTF-8/UTF-16 source DTD and stylesheet DTD were rejected without changing the case. |
| IBM ANX schema/application | NOT TESTED | No vendor schema or IBM application was used. |
| Operational SQL schedule integration | NOT TESTED | No scheduler was configured to invoke the new CLI. |

Implementation detail, exact commands, file limits, fixture digest, and remaining validation: [XML-XSLT-IMPORT-01](evidence/anx/XML-XSLT-IMPORT-01-linux-20261128.md).

## Desktop XML/XSLT import workflow — 2026-11-28

The **Import…** menu now accepts an XML input and trusted stylesheet path. Transform and ANX parsing run in the background; a result is discarded if the analyst switches charts before completion.

| Gate | Result | Evidence |
| --- | --- | --- |
| Offline Rust suite | PASS | 82 passed, 0 failed, 3 ignored; includes background worker DTD error routing. |
| Locked offline check and debug/release builds | PASS | All exited 0. Final debug SHA-256 `5013c713fdac357dd2bdb691a1b1b62b4ee9edd9ed1a07a426efb8651b6b4cba`; final release SHA-256 `4f37a78a91230b8c1aeafc16d0d3aedc18638dd83bb56eaf2172d504cf24c08d`. |
| XSLT import acceptance on debug/release | PASS | Each imported 8 entities and 8 relationships and rejected DTD cases without changing the destination case. |
| Native UI interaction and IBM schema/application | NOT TESTED | Headless worker and CLI evidence do not prove pointer/keyboard interaction or IBM compatibility. |

Evidence and next gates: [XML-XSLT-IMPORT-02](evidence/anx/XML-XSLT-IMPORT-02-desktop-20261128.md).

## SQL selected-entity seeded query review — 2026-11-28 (search and bulk selection follow-up)

SQL Review binds an active-chart SQL identity to a one-off parameter, pages through read-only query results 200 source rows at a time, carries selections across pages, displays bounded transient unmapped query fields, filters each page, and bulk-selects only visible matching rows. It adds explicitly selected relationships without recording a snapshot or automation run. Paging requires deterministic SQL ordering and preserves saved automation configuration.

| Gate | Result | Evidence |
| --- | --- | --- |
| Formatting, diff, and full offline Rust suite | PASS | `cargo fmt --all`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` exit 0; 89 passed, 0 failed, 3 ignored. |
| Locked offline check | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0. |
| Locked offline release build | PASS | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` exited 0; binary SHA-256 `dbc6b600c0ef79a3e0876846b2a43fa314bf9c686826c6a02fc3800632c0003f`. |
| Per-user launcher/icon install acceptance | PASS | Installer and isolated acceptance exited 0; desktop menu and shortcut match, SVG/PNG and MIME assets match, and installed executable matches release. |
| Native interaction and IBM compatibility | NOT TESTED | Headless state regression does not prove native pointer interaction or i2 Analyze integration. |

Details: [SQL-SEED-01](evidence/sql-automation/SQL-SEED-01-one-off-parameter-20261128.md).

## Multi-entity SQL seed review — 2026-11-28

SQL Review can bind a shared SQL identity source from multiple selected entities as a JSON parameter for SQLite `json_each`. It omits sources where any selected entity has no identity or more than one distinct identity, and switches the current query path to the selected source database when binding. Single-entity binding now follows the same path rule. The binding stays in the one-off review draft; the analyst still validates results and selects relationships to add.

| Gate | Result | Evidence |
| --- | --- | --- |
| Shared identity source, JSON parameter, SQLite expansion, and SQL Review event | PASS | [SQL-SEED-02](evidence/sql-automation/SQL-SEED-02-multi-entity-json-seed-20261128.md). |
| Formatting, diff, offline check, full Rust suite | PASS | Formatting and diff checks exited 0; offline check exited 0; 94 passed, 0 failed, 3 ignored. |
| Locked offline release build | PASS | Exit 0; release SHA-256 `8d1c1087cdbe126785ba6ca57721a3f2f704ab08e537d9dcd0a0b11d4b739c04`. |
| Current-user launcher and graphics synchronization | PASS | Installed binary matches release; menu and desktop shortcut, SVG/PNG icons, MIME definition, and SQL helper match package assets. Isolated installer acceptance passed. |
| IBM connector/schema and native pointer interaction | NOT TESTED | This local SQLite seed helper is not an i2 Analyze external-search connector; headless UI tests do not establish native interaction. |

## Commented SQL query-plan inspection — 2026-11-28

Read-only query-plan inspection normalizes a terminal semicolon and comments with the SQL-aware statement parser used by seeded paging. The SQLite regression binds a typed parameter, checks returned planner steps, and verifies source bytes remain unchanged.

| Gate | Result | Evidence |
| --- | --- | --- |
| Formatting, diff, locked check, full Rust suite | PASS | Formatting and diff checks exit 0; offline check exits 0; 90 passed, 0 failed, 3 ignored. |
| Parameterized commented-query plan and source read-only check | PASS | [SQL-PLAN-01](evidence/sql-automation/SQL-PLAN-01-commented-readonly-query-20261128.md). |
| Locked offline release build | PASS | Exit 0; release SHA-256 `52c2a22db4b6c762bb88103137bab7b8419bce8189d7765464c3727d4efd1339`. |
| Launcher and graphics synchronization | PASS | Current-user installation and isolated acceptance passed; release binary, desktop entry, SVG/PNG icons, MIME entry, and SQL helper match package assets. |
| Native window and interaction | PARTIAL | X11 window mapped at 1440×900, but the display became unavailable to screenshot/input tools; visual and pointer/keyboard interaction remain unverified. |

## Current-branch Clinton SQL QA — 2026-11-28

The primary local Clinton corpus regression was rerun against the installed Rust release. Read-only SQL preflight and saved-run replay passed for 6,173 relationship rows, zero skipped rows, and zero added/removed/changed deltas. The default-redacted report covers all 2,813 entities and 6,173 relationships, with 643 communities and 291 proxy candidates; all output labels are in bounds. PDF, case, and database hashes remained unchanged. The case still contains 2,793 saved out-of-range entity positions; this report remaps positions only in the export and does not rewrite the saved case. Qwen and human content review were not part of this check. See [CLINTON-CORPUS-QA-06](evidence/sql-automation/CLINTON-CORPUS-QA-06-current-branch-20261128.md) and the [aggregate JSON](evidence/sql-automation/CLINTON-CORPUS-QA-06-current-branch-20261128.json).

## Chart coordinate normalization — 2026-11-28

The **View… → Normalize chart coordinates** action rebases active-chart entities and labels into the 0–1 coordinate frame when entity positions are anomalous. Regression coverage verifies screen-position preservation at non-default zoom and pan, label normalization, idempotence, and headless menu access. The full Rust suite (112 passed, 0 failed, 3 ignored), locked offline check, optimized release build, isolated install acceptance, and installed-release Clinton SQL QA pass. The local candidate case still contains 2,793 out-of-range positions because the action was not applied or saved. Native visual/input and IBM application acceptance remain untested. See [CHART-COORDINATE-REBASE-01](evidence/vector-ui/CHART-COORDINATE-REBASE-01-linux.md) and [CLINTON-CORPUS-QA-07](evidence/sql-automation/CLINTON-CORPUS-QA-07-normalized-coordinates.md).

## Current installed candidate — Clinton corpus QA — 2026-11-28

The installed Rust binary (`819dd79e…`, built from product source `5cbb1a9`) passed query-only preflight and replayed the latest saved SQL capture against the local read-only Clinton SQLite source: 6,173 relationship rows, zero skipped rows, and zero added, removed, or changed records. Its default-redacted analysis packet covers 2,813 entities, 6,173 records, 643 communities, 945 cross-community contact rows, and 291 proxy candidates; all rendered entity centers and labels are in bounds. PDF, case, and database hashes were unchanged. The report contains only hashes and aggregate metadata. Qwen content inference, human review, PDF extraction completeness, native interaction on the real case, and IBM validation were not established. See [CLINTON-CORPUS-QA-08](evidence/sql-automation/CLINTON-CORPUS-QA-08-current-installed-20261128.md) and its [aggregate report](evidence/sql-automation/artifacts/CLINTON-CORPUS-QA-08-current-installed-20261128.json).

The same installed executable opened the local Clinton case in a native 1440×900 X11 window using an isolated XDG data directory. No save was performed; the case hash remained unchanged. This verifies launch/window creation only. The real-case chart screenshot and pointer/keyboard interaction were not retained or accepted because the window exposes real email data. See [CLINTON-NATIVE-OPEN-01](evidence/deployment/CLINTON-NATIVE-OPEN-01-linux-20261128.md).

## SQL automation messy-fixture acceptance — 2026-11-28

The installed release passes the full disposable SQL automation harness. Two snapshots each contain four connections; the harness validates comparison deltas, matching CSV/TSV round trips, read-only query preflight, schema-drift rejection, a reviewed missing-column repair, failed-run history, and interrupted-batch resume. Source and case immutability gates pass for the relevant operations. All test data remains fictional and in `/tmp`. See [SQL-AUTO-11](evidence/sql-automation/SQL-AUTO-11-current-installed-20261128.md) and its [sanitized aggregate report](evidence/sql-automation/artifacts/SQL-AUTO-11-current-installed-20261128.json).

The same installed release passes a separate joined-header SQL scale run with two snapshots of 7,121 rows, 7,121 distinct composite record IDs, 4,121 repeated endpoint pairs, nullable joined attributes, a confidence-decline comparison, zero skipped rows, and atomic case persistence. The fixture mutates between snapshots to create the comparison; each query capture is source-read-only. See [SQL-SCALE-02](evidence/sql-automation/SQL-SCALE-02-current-installed-20261128.md) and its [aggregate report](evidence/sql-automation/artifacts/SQL-SCALE-02-current-installed-20261128.json).

## Clinton-scale topology condensation — 2026-11-28

A non-ignored test generates a fictional 2,813-entity/6,173-record layered graph with 577 same-hop groups, 685 isolates, 64 origin group contacts, high-degree proxies, and repeated parallel records. It proves that the map remains bounded to 48 groups and the full interaction index remains available for omitted items, while distinct groups, counterpart entities, endpoint pairs, and record multiplicity stay separate. A second starburst fixture gives one entity 2,812 distinct group contacts and 6,173 records; the map shows 47 spokes plus the hub and retains all hub interactions and source-record indices for expansion. The retained real Clinton case passes both bounded-sampling and production-UI render tests: 48 groups, 47 sampled contact pairs, 1,315 represented records, and 23→3 sampled crossings at 1440×1600. A further headless UI action regression verifies that named group members appear in contact rows and exact-pair summaries. Frame timings are diagnostic only; no performance claim is made. See [PROXIMITY-MAP-CLINTON-SCALE-02](evidence/vector-ui/PROXIMITY-MAP-CLINTON-SCALE-02-20261128.md), its [aggregate metrics](evidence/vector-ui/artifacts/PROXIMITY-MAP-CLINTON-SCALE-02-20261128.json), [the starburst case](evidence/vector-ui/PROXIMITY-MAP-CLINTON-STAR-01-20261128.md), and [contact-label regression](evidence/vector-ui/PROXIMITY-MAP-ENTITY-LABELS-01-20261128.md).

The silo-mesh follow-up adds eight separate 350-member communities with eight brokers, sparse cross-silo ties, 6,173 total relationship records, and four isolates. Its reducer regression verifies 17 retained groups over two hop layers, broker summaries covering the origin and all eight silos, and accounting for every record across cross-group and internal ties. A production headless Chart/Analysis-pane regression opens the same fixture, invokes **Measure hop layers**, renders the topology, sets a broker group selection, and verifies its nine group contacts in the drilldown. `cargo fmt --all -- --check` and the full locked offline Rust suite pass (119 passed, 0 failed, 3 ignored). Native visual/input review and IBM validation remain untested. See [PROXIMITY-MAP-SILO-MESH-01](evidence/vector-ui/PROXIMITY-MAP-SILO-MESH-01-20261128.md).

## Current topology-label candidate installation — 2026-11-28

The optimized candidate built from source `b25f5ae` is installed to the current user's launcher. Its binary hash matches the release build; the Desktop/menu entries, scalable/high-resolution icons, automation helper, and case MIME definition pass isolated Linux user-install acceptance. Native launch remains blocked: X11 cannot open `:0`, and the Wayland launch exits in Winit with `Connection(NoCompositor)`. See [LOCAL-INSTALL-18](evidence/deployment/LOCAL-INSTALL-18-current-topology-labels-20261128.md).

## Current-branch SQL automation and joined-header scale — 2026-11-28

Source `51573272e9ab4c03a288b15fe205b04960f51cfe` builds successfully in locked offline debug mode. The disposable SQL automation harness passes query-only preflight, schema-drift rejection, failure retention, structured schema diagnosis, reviewed query repair, partial-batch recovery, configuration-mismatch rejection, and CSV/TSV round trips. The joined-header scale harness captures and compares two 7,121-row snapshots with composite record IDs, 4,121 repeated endpoint pairs, nullable attributes, zero skipped rows, and source-read-only queries. IBM Series Import and live platform schedule dispatch are not tested. See [SQL-AUTO-12](evidence/sql-automation/SQL-AUTO-12-current-branch-20261128.md) and its [sanitized aggregate reports](evidence/sql-automation/artifacts/SQL-AUTO-12-20261128.json).

The IBM handoff follow-up extends the SQL automation acceptance harness to exercise `--export-latest-sql-snapshot` by job and trigger, selecting the newest successful saved capture and confirming four CSV rows, populated scalar `source_entity_id` / `target_entity_id` fields, and an unchanged case hash. Documentation distinguishes this on-demand export from the automatically refreshed per-job chart CSV, which preserves namespaced JSON external IDs. Receiver mapping and import-report acceptance remain open. See [IBM-SERIES-IMPORT-SCALAR-IDS-01](evidence/sql-automation/IBM-SERIES-IMPORT-SCALAR-IDS-01-20261129.md).
