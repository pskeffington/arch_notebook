# Current-head desktop import scale QA — CSV and GraphML

## Outcome

**PASS** — both large import UI acceptance scenarios completed on the current source, using generated fixtures.

| Flow | Input / resulting data | Elapsed | UI frame maximum | Result |
| --- | --- | ---: | ---: | --- |
| CSV wizard, inspect, map, apply | 29,427,833-byte CSV; 50,000 entities + 500,000 links; all 550,000 rows observed | 2,347 ms worker plus apply | 10.067 ms polling frame | PASS |
| GraphML import through UI | 5,066,856-byte GraphML; 10,000 entities + 90,000 links | 6,289 ms | 7.779 ms polling frame | PASS |

The CSV flow exercised the Data page import menu, background file inspection, the import wizard, field mapping, and background application into a new chart. The GraphML flow exercised asynchronous import and application and verified the active chart switched to the imported 10k/90k chart. Both frame maxima were below the test's 16.7 ms target.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --nocapture
```

Both commands exited `0`; each focused test reported 1 passed, 0 failed, 222 filtered. CSV test duration was 2.52 s; GraphML test duration was 6.33 s. Temporary synthetic fixtures were removed by the test routines.

## Limits

These are headless UI/CPU tests on generated data. They do not establish desktop compositor/GPU timing, third-party format interoperability, or behavior on the Clinton mailbox corpus.
