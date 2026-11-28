# CLINTON-QWEN-GPU-RUNTIME-PROBE-01 — device access check

## Handoff

- **Task / owner:** Resume Qwen-on-GPU setup and determine whether this execution context can reach the installed GPU; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `5cbb1a9d65441feb9d3f5edc04e77fcf4060cff5`.
- **Helper:** `tools/run-clinton-qwen-gpu-demo.sh`, SHA-256 `a74e781e51bfeaf98bba16e544fd941fec531060a95c508e7f4ea467ee78240a`; same hash as `/home/sysadmin/.local/bin/arch-notebook-clinton-qwen-gpu-demo`.
- **Probe time:** 2026-11-28 23:41 UTC.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Host GPU discoverable in sysfs | PASS, partial | `/sys/class/drm` contains `card1` and `renderD128` links under PCI path `0000:03:00.0`. This only proves host DRM metadata is visible. |
| GPU device node accessible to this process | BLOCKED | `ls -la /dev/dri` returns `No such file or directory`; no `/dev/nvidia*`, `/dev/kfd`, or render device nodes appear in `/dev`. |
| NVIDIA kernel interface | NOT PRESENT | `/proc/driver/nvidia` and `/sys/module/nvidia` are absent. The host DRM metadata does not establish which driver/device is present. |
| Ollama daemon/API reachable | BLOCKED | `ollama ps` reports no running instance; request to `127.0.0.1:11434` fails with `operation not permitted`. `systemctl --user` cannot connect to the user bus from this process. |
| GPU helper contract | PASS, synthetic only | `python3 scripts/test-qwen-gpu-demo-launcher.py` passes device selection, explicit override, nonzero-offload requirement, private-output, ten-page validation, and fail-closed cases. It does not launch real inference. |
| Real GPU inference | BLOCKED | No inference was started. No CPU fallback was used. |

## Next action

Run the installed `arch-notebook-clinton-qwen-gpu-demo` from the normal host user session that owns the display and GPU, where `/dev/dri/renderD128` is accessible. The helper must list a Vulkan/CUDA/ROCm device, then record a nonzero `offloaded N/N layers to GPU` backend line and pass bounded output validation. If Ollama is the intended processing service instead, first start its existing user service from that host session and verify `ollama ps` plus the GPU assignment; this sandbox cannot control the user bus or reach its loopback endpoint. Do not import a response unless the evidence sidecar records PASS.
