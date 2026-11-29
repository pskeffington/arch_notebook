# GUI-QA-COMMUNITY-REVIEW-02 · exact-head package and desktop launch

- **Task / owner:** Large-scale graph UI acceptance; orchestration session.
- **Source commit:** `b9146d77fb4baa5ca75d3608f2a40431049a44e3` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** Rebuild the Linux GUI QA bundle from the pushed source, run its offline checks, and attempt the fictional 12-entity/22-record community fixture through the native launcher.

## Results

| Check | Result | Evidence |
| --- | --- | --- |
| Locked offline Rust suite | **PASS** | 133 passed, 0 failed, 3 ignored; `cargo test --locked --offline`; exit 0. Two ignored tests require the retained Clinton case and were run through the separate corpus acceptance evidence. |
| Formatting and GUI QA helper suite | **PASS** | Package script formatting check, 17 Python checks, Qwen privacy self-test (no request made), and shell syntax checks all passed. |
| Locked offline release build | **PASS** | `cargo build --release --locked --offline`; exit 0. Binary SHA-256 `bf3ecc1128778b98727cf6d7af32d2e3ee834bf661d40d89c0e0f38a87712efb`. |
| GUI QA package | **PASS** | `/tmp/arch-notebook-gui-qa-b9146d77fb4b.tar.gz`; SHA-256 `2953dfbd016ea84cc363974c837b3e1c24a9b8df6d12ecea9a8b43e5b35044cc`. Package fixture and tool digests validate. |
| Default isolated launch preflight | **BLOCKED** | Bubblewrap cannot create the network namespace: `Failed to create NETLINK_ROUTE socket: Operation not permitted`. The runner fails closed and records `BLOCKED`. |
| Trusted review launch with `--allow-app-network` | **FAIL (environment startup)** | Bundle/fixture checks pass, but the binary exits before opening a window: Wayland `Connection(NoCompositor)`. No GUI interaction occurred. |
| X11 availability | **BLOCKED** | `xwininfo -root -tree` exits 1: unable to open display `:0`. |
| Qwen inference and analyst packet UI flow | **NOT RUN** | No native review report or saved-copy packet was produced; Qwen status remains `NOT_RUN`. |
| GPU/compositor measurements | **BLOCKED** | `/dev/dri` and `/dev/kfd` are absent in this execution context. |

The exact-head package preflight reports application version, source inputs, binary, both fixture digests, and QA tool integrity as `PASS`. Its sandbox namespace result remains `BLOCKED`. The host-network runner result confirms that the Wayland socket in this session has no compositor; this is an environment limitation, not evidence that UI acceptance passed or that product rendering failed after startup.

## Clinton corpus and Qwen ledger cross-reference

The latest retained Clinton acceptance remains `PASS` for read-only SQL replay and aggregate topology/render checks: 2,813 entities, 6,173 links, zero replay delta, 643 communities, 945 cross-community contact rows, and 291 proxy candidates. The source PDF hash was unchanged; PDF completeness and human review are not established. See [Clinton corpus QA](../sql-automation/CLINTON-CORPUS-QA-D4-20261129.json).

The Qwen ledger remains explicit: Clinton aggregate-only local Qwen output is limited to structural totals and includes one excluded unsupported explanation; **Clinton email-content Qwen inference is not accepted**. A separate ten-document NARA batch contains five quote-traceable review candidates, all still review-required. GPU Qwen inference is unavailable here. See [Clinton/Qwen evidence reconciliation](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md).

## Handoff

- **Changed paths:** this evidence report; roadmap and README links/status summary.
- **Next action:** rerun the bundled fixture in an input-capable desktop session with an available display/compositor, complete the manual community checklist and redacted packet export, then attach run/packet digests. Run Qwen only in the intended inference environment and record model/device provenance separately.
- **Release status:** **BLOCKED** on native UI, packet flow, actual Qwen inference, and GPU/compositor evidence. No release or deployment claim is made.
