# Arch Notebook 0.1.0

> Draft for owner and release-review approval. Confirm that `v0.1.0` is unused, validate every claim against the final tagged candidate, and remove this draft notice before publication.

Arch Notebook is a native Rust desktop workbench for relationship analysis, source reconciliation, and longitudinal SQL investigations. It keeps case files, snapshots, automation configuration, and run history on the analyst's machine.

## Included

- Build and inspect entity/link charts, timelines, relationship records, paths, and source evidence.
- Analyze connected groups, communities, hop layers, cross-group contacts, and proxy candidates, with bounded large-graph overviews and drilldown to represented records.
- Inspect SQLite schemas and run read-only SQL captures as immutable snapshots; compare capture history and review schema changes.
- Create repeatable SQL automation jobs with preflight, bounded run history, failure records, and recovery tooling.
- Import/export CSV and TSV, GraphML, KML, and the supported subset of ANX chart XML; adapt trusted XML feeds through the optional XSLT path.
- Use Linux desktop packages/archives and macOS application bundles produced by the project build workflow.

## Limits and validation status

- IBM Analyst's Notebook schema/application import compatibility has not been validated. ANX and CSV/TSV output are candidate interchange formats; do not treat this release as IBM-certified.
- The CI macOS bundles are unsigned. Direct distribution outside macOS development settings requires a separately signed and notarized build.
- Automated scheduler installer harnesses do not prove live timer dispatch on every host. Review scheduler status and run history before relying on recurring captures.
- Native pointer/keyboard review on the current release candidate has not been recorded. Headless UI and build results do not establish native usability or visual parity.
- Database schema version is a drift signal, not proof of changed meaning. SQL captures are read-only against source databases; analysts remain responsible for query meaning, identity rules, source completeness, and interpretation.

## Data handling

Case data, SQL snapshots, and run history are stored locally. The product does not require a hosted account or transmit case contents to a service. Review local file permissions and backup policy for sensitive investigations.

## Install and verify

Download the archive/package for the target platform and verify its SHA-256 against `SHA256SUMS` before installation. Follow the [build and deployment guide](docs/build-and-deploy.md) for platform-specific steps. Keep the checksum file with the downloaded artifact.
