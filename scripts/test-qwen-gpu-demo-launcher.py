#!/usr/bin/env python3
"""Exercise the GPU-only Qwen demo launcher with private synthetic fixtures."""

from __future__ import annotations

import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parent.parent
RUNNER = ROOT / "tools/run-clinton-qwen-gpu-demo.sh"
PAGES = [2, 828, 1499, 2266, 3179, 3936, 4716, 5491, 6308, 7121]


def write_fake_runner(path: Path) -> None:
    source = '''#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys

args = sys.argv[1:]
with open(os.environ["FAKE_LLAMA_CALL_LOG"], "a", encoding="utf-8") as log:
    log.write(" ".join(args) + "\\n")
if "--list-devices" in args:
    print(os.environ.get("FAKE_LLAMA_DEVICES", "Available devices:\\n  Vulkan0 (fixture GPU)"))
    raise SystemExit(0)
required = {"--device": os.environ["FAKE_LLAMA_EXPECTED_DEVICE"], "--gpu-layers": "all", "--n-predict": "900"}
for name, value in required.items():
    if args[args.index(name) + 1] != value:
        raise SystemExit(f"missing explicit GPU demo argument: {name} {value}")
if "--log-file" not in args:
    raise SystemExit("launcher did not route llama.cpp diagnostics to an explicit log file")
backend_log = Path(args[args.index("--log-file") + 1])
root = Path(os.environ["CLINTON_QWEN_DEMO_DIR"])
pages = [2, 828, 1499, 2266, 3179, 3936, 4716, 5491, 6308, 7121]
records = []
for page in pages:
    text = " ".join((root / f"page-{page:04d}.txt").read_text().split())
    quote = " ".join(text.split()[:4])
    if os.environ.get("FAKE_LLAMA_BAD_QUOTE") == "1":
        quote = "not present in source"
    records.append({"page": page, "email_like": True, "header_fields_present": ["from"],
                    "body_text_present": True, "quote_check": quote, "qa_note": None})
print(json.dumps({"records": records, "limitation": "synthetic acceptance output"}))
if os.environ.get("FAKE_LLAMA_OFFLOAD", "1") == "1":
    backend_log.write_text("offloaded 8/8 layers to GPU\\n", encoding="utf-8")
'''
    path.write_text(source, encoding="utf-8")
    path.chmod(0o755)


def invoke(root: Path, runner: Path, *, devices: str, call_log: Path,
           device: str | None = None, expected_device: str = "Vulkan0",
           offload: bool = True, bad_quote: bool = False) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    env.update({
        "CLINTON_QWEN_DEMO_DIR": str(root),
        "CLINTON_QWEN_MODEL": str(root / "fixture-model.gguf"),
        "LLAMA_COMPLETION": str(runner),
        "FAKE_LLAMA_DEVICES": devices,
        "FAKE_LLAMA_EXPECTED_DEVICE": expected_device,
        "FAKE_LLAMA_CALL_LOG": str(call_log),
        "FAKE_LLAMA_OFFLOAD": "1" if offload else "0",
        "FAKE_LLAMA_BAD_QUOTE": "1" if bad_quote else "0",
    })
    if device is not None:
        env["LLAMA_GPU_DEVICE"] = device
    else:
        env.pop("LLAMA_GPU_DEVICE", None)
    return subprocess.run(
        [str(RUNNER)], cwd=ROOT, env=env, capture_output=True, text=True, check=False
    )


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="arch-notebook-qwen-gpu-demo-") as temporary:
        root = Path(temporary)
        (root / "fixture-model.gguf").write_bytes(b"synthetic model placeholder")
        (root / "demo-prompt.txt").write_text("Synthetic pages only.\n", encoding="utf-8")
        for page in PAGES:
            (root / f"page-{page:04d}.txt").write_text(
                f"synthetic quoted phrase page {page} fixture body", encoding="utf-8"
            )
        fake_runner = root / "fake-llama-completion"
        write_fake_runner(fake_runner)

        call_log = root / "gpu-calls.log"
        success = invoke(root, fake_runner, devices="Available devices:\n  Vulkan0: fixture GPU", call_log=call_log)
        if success.returncode != 0:
            raise SystemExit(f"synthetic GPU path failed: {success.stdout}{success.stderr}")
        invocation = call_log.read_text(encoding="utf-8")
        if "--device Vulkan0" not in invocation or "--gpu-layers all" not in invocation:
            raise SystemExit("launcher did not auto-select the enumerated Vulkan device and request GPU layers")
        outputs = [path for path in root.glob("gpu-qwen-output-*.json") if not path.name.endswith(".evidence.json")]
        logs = [path for path in root.glob("gpu-qwen-output-*.log") if not path.name.endswith(".stderr.log")]
        stderr_logs = list(root.glob("gpu-qwen-output-*.stderr.log"))
        evidence = list(root.glob("gpu-qwen-output-*.evidence.json"))
        if len(outputs) != 1 or len(logs) != 1 or len(stderr_logs) != 1 or len(evidence) != 1:
            raise SystemExit(f"successful path artifact counts differ: outputs={outputs}, logs={logs}, stderr={stderr_logs}, evidence={evidence}; stderr={success.stderr}")
        if any(stat.S_IMODE(path.stat().st_mode) != 0o600 for path in outputs + logs + stderr_logs + evidence):
            raise SystemExit("successful path did not keep output and backend log private")
        if "10 page records" not in success.stdout:
            raise SystemExit("successful path omitted output validation confirmation")
        manifest = json.loads(evidence[0].read_text(encoding="utf-8"))
        if manifest["result"] != "PASS" or manifest["gpu_offload"] != "offloaded 8/8 layers to GPU":
            raise SystemExit("successful manifest did not capture GPU offload acceptance")
        if manifest["output_sha256"] is None or manifest["backend_log_sha256"] is None:
            raise SystemExit("successful manifest omitted output or backend-log digest")
        outputs[0].unlink()
        logs[0].unlink()
        stderr_logs[0].unlink()
        evidence[0].unlink()

        call_log.unlink()
        override = invoke(
            root, fake_runner,
            devices="Available devices:\n  Vulkan0: fixture Vulkan GPU\n  CUDA0: fixture CUDA GPU",
            call_log=call_log, device="CUDA0", expected_device="CUDA0",
        )
        if override.returncode != 0 or "--device CUDA0" not in call_log.read_text(encoding="utf-8"):
            raise SystemExit(f"explicit device override failed: {override.stdout}{override.stderr}")
        [path for path in root.glob("gpu-qwen-output-*.json") if not path.name.endswith(".evidence.json")][0].unlink()
        [path for path in root.glob("gpu-qwen-output-*.log") if not path.name.endswith(".stderr.log")][0].unlink()
        list(root.glob("gpu-qwen-output-*.stderr.log"))[0].unlink()
        list(root.glob("gpu-qwen-output-*.evidence.json"))[0].unlink()

        call_log.unlink()
        no_device = invoke(root, fake_runner, devices="Available devices:\n  (none)", call_log=call_log)
        calls = call_log.read_text(encoding="utf-8").splitlines()
        if no_device.returncode == 0 or "no CPU fallback" not in no_device.stderr:
            raise SystemExit("no-device path did not fail closed with a clear message")
        if calls != ["--list-devices"]:
            raise SystemExit("inference runner was invoked despite missing GPU device")
        blocked_manifest = list(root.glob("gpu-qwen-output-*.evidence.json"))
        if len(blocked_manifest) != 1:
            raise SystemExit("missing-device preflight did not create one evidence manifest")
        blocked = json.loads(blocked_manifest[0].read_text(encoding="utf-8"))
        if blocked["result"] != "BLOCKED" or blocked["inference_started"] or blocked["output_sha256"] is not None:
            raise SystemExit("missing-device manifest did not distinguish preflight block from inference")
        if blocked["device_inventory_sha256"] is None or stat.S_IMODE(blocked_manifest[0].stat().st_mode) != 0o600:
            raise SystemExit("missing-device manifest omitted inventory digest or private permissions")
        blocked_manifest[0].unlink()

        call_log.unlink()
        no_offload = invoke(root, fake_runner, devices="Available devices:\n  Vulkan0: fixture GPU", call_log=call_log, offload=False)
        if no_offload.returncode == 0 or "unverified private output retained" not in no_offload.stderr:
            raise SystemExit("backend without GPU offload evidence was incorrectly accepted")
        if any(not path.name.endswith((".unverified.json", ".evidence.json")) for path in root.glob("gpu-qwen-output-*.json")):
            raise SystemExit("unverified output was left with the accepted-result filename")
        if len(list(root.glob("gpu-qwen-output-*.unverified.json"))) != 1:
            raise SystemExit("output without backend offload evidence was not retained for private diagnosis")
        failed_manifest = json.loads(list(root.glob("gpu-qwen-output-*.evidence.json"))[0].read_text(encoding="utf-8"))
        if failed_manifest["result"] != "FAIL" or failed_manifest["output_sha256"] is None:
            raise SystemExit("offload failure manifest omitted its failure state or private-output digest")
        for path in list(root.glob("gpu-qwen-output-*.unverified.json")) + [path for path in root.glob("gpu-qwen-output-*.log") if not path.name.endswith(".stderr.log")] + list(root.glob("gpu-qwen-output-*.stderr.log")):
            path.unlink()
        list(root.glob("gpu-qwen-output-*.evidence.json"))[0].unlink()

        call_log.unlink()
        bad_quote = invoke(root, fake_runner, devices="Available devices:\n  Vulkan0: fixture GPU", call_log=call_log, bad_quote=True)
        if bad_quote.returncode == 0 or "quote validation failed" not in bad_quote.stderr:
            raise SystemExit("untraceable quote output was incorrectly accepted")
        if any(not path.name.endswith((".unverified.json", ".evidence.json")) for path in root.glob("gpu-qwen-output-*.json")):
            raise SystemExit("quote-invalid output was left with the accepted-result filename")
        if len(list(root.glob("gpu-qwen-output-*.unverified.json"))) != 1:
            raise SystemExit("quote-invalid output was not retained privately for diagnosis")

    print("PASS: automatic GPU selection, explicit device override, offload, private output, ten-page validation, fail-closed device/offload/quote checks")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
