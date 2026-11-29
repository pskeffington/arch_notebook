# Operator review-screen capture — render only

- **Task / owner:** SNG-DELIVERY-002 current operator-screen observation; orchestration session.
- **Repository checkpoint:** `/tmp/arch-notebook-remote-candidate`, branch `codex/ui-00-chart-nested-conditions`, HEAD `6bbd83dee66414b3de056afb4d413e907b854b17` at capture review time.
- **Window identity:** The screenshot shows `Arch Notebook · Link Analysis` with `HARBOR LIGHT // SAMPLE CASE`, described in-app as a fictional sample relationship investigation. The process ID and executable path were not visible to this session; the rendered binary/source commit is **NOT ESTABLISHED**.
- **Capture:** [cropped application window](artifacts/REVIEW-SCREEN-OPERATOR-01-20261129.png), 1364×1408, SHA-256 `b5b9e8e5aaf64e23677650f6d47f0efdb64931bbf291c18768f5a8ae68d3bdeb`. Spectacle produced the 2560×1440 desktop image at `/tmp/arch-notebook-review-screen-current.png`, SHA-256 `22064a48c28a4980dd5919060f9da1f6e15ee698160474a83451f39290413997`; only the application window was retained in the repository.

## Observations

- The Analysis view and chart render. The case reports 5 entities and 5 relationships; the sidebar exposes Most Connected, Geodesic Layers, Network Groups, Detected Communities, Network Bridges, and Shortest Path.
- The community action is explicitly described in the UI as an exploratory partition and says it does not identify real-world groups. This wording matches the roadmap's structural-only interpretation.
- In this narrowed window, the Analysis sidebar instructions and controls are small. The long diagonal `DELIVERS TO` route appears low-contrast and visually interrupted around its label in the still image. These are review prompts only: no zoom, resize, hover, or pointer action was available to determine whether they are functional defects.
- The screenshot is a small fictional case. It does not exercise dense-route sampling, community selection, cross-community drilldown, Arrange/Restore, or the current large-import candidate.

## Gate results

| Gate | Result | Evidence |
| --- | --- | --- |
| Operator desktop capture | **PASS, render only** | `spectacle -b -n -o /tmp/arch-notebook-review-screen-current.png` exited 0. The application window is visible in the resulting desktop image. |
| Window-binary/source provenance | **NOT ESTABLISHED** | Process inspection did not show an Arch Notebook PID in this session; no window-to-executable mapping was available. Do not treat this image as exact-current-source evidence. |
| Native input and task interaction | **NOT TESTED** | No pointer or keyboard actions were sent. Community selection, exact-record drilldown, pan/zoom, and Arrange/Restore remain open. |
| Large-graph rendering and performance | **OUT OF SCOPE FOR THIS IMAGE** | Refer to the separate synthetic 10k and Clinton-scale headless/render evidence; this screenshot does not validate those results. |

Capture commands (Spectacle exited 0; the image-crop command exited 0):

```sh
spectacle -b -n -o /tmp/arch-notebook-review-screen-current.png
magick /tmp/arch-notebook-review-screen-current.png \
  -crop 1364x1408+1196+31 +repage \
  docs/evidence/vector-ui/artifacts/REVIEW-SCREEN-OPERATOR-01-20261129.png
```

The artifact updates the prior status from “no display capture available” to “operator-screen capture available, provenance unknown.” It does not clear the native interaction gate or establish current-candidate acceptance.
