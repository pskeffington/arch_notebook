# Selected-route fix launcher refresh — 2026-11-29

- **Source commit:** `be6c3de49971231e088d79825673897fd76fa840`.
- **Build:** `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0.
- **Installed binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `938960dbbb60c8e182a27ade014b3266fcd385497ba4df9417eadf04fdfeb228`, matching the optimized build.

The current-user installer refreshed the executable, menu and Desktop shortcut, case MIME registration, automation helper, and application icons. `desktop-file-validate` passed for the menu and Desktop entries; the two entries are byte-identical. The isolated installer acceptance passed, confirming the installed executable matches the package binary and both installed icons match repository assets. `update-desktop-database` and `kbuildsycoca6 --noincremental` completed successfully.

Installed SVG SHA-256: `2807b09bd0b4cd13ebeeb58620ba8ca60330dae8bff313c0f32b1b5117fd77e8`. Installed PNG SHA-256: `c5de11f0910852848de318e335e59e198b289c9a4260457679401060995eca88`.

The existing window was not terminated or relaunched. The Desktop and menu shortcuts now open the optimized build containing the selected-route crossing fix. Native screenshot and input review remain unverified in this execution context.
