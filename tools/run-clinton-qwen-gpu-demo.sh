#!/usr/bin/env bash
set -euo pipefail

demo_dir="${CLINTON_QWEN_DEMO_DIR:-/tmp/clinton-qwen-demo-20261128}"
model="${CLINTON_QWEN_MODEL:-/home/sysadmin/.ollama/models/blobs/sha256-02d45dc1cf451ba2475ac33b301c2dd8f985abe4c182ce04a1f2f5bf0260278d}"
runner="${LLAMA_COMPLETION:-/home/sysadmin/.local/lib/llama.cpp/b12618/llama-b12618/llama-completion}"
requested_device="${LLAMA_GPU_DEVICE:-}"
prompt="$demo_dir/demo-prompt.txt"
pages=(2 828 1499 2266 3179 3936 4716 5491 6308 7121)

fail() {
  printf 'Clinton Qwen GPU demo: %s\n' "$1" >&2
  exit 1
}

[[ -x "$runner" ]] || fail "llama.cpp runner is missing or not executable: $runner"
[[ -r "$model" ]] || fail "local Qwen model blob is unavailable"
[[ -s "$prompt" ]] || fail "private demo prompt is unavailable: $prompt"

umask 077
output="$demo_dir/gpu-qwen-output-$(date -u +%Y%m%dT%H%M%SZ).json"
log="${output%.json}.log"
stderr_log="${output%.json}.stderr.log"
evidence="${output%.json}.evidence.json"
unverified_output="${output%.json}.unverified.json"
write_preflight_evidence() {
  local reason="$1" inventory="$2"
  python3 - "$evidence" "$model" "$reason" "$inventory" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile

path, model, reason, inventory = sys.argv[1:]
def digest_bytes(value):
    return hashlib.sha256(value.encode("utf-8")).hexdigest()

def digest_file(value):
    file = Path(value)
    if not file.is_file():
        return None
    sha = hashlib.sha256()
    with file.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()

payload = {
    "schema_version": 1,
    "suite": "arch_notebook_clinton_qwen_gpu_demo",
    "result": "BLOCKED",
    "device": None,
    "gpu_offload": None,
    "device_inventory_sha256": digest_bytes(inventory),
    "model_sha256": digest_file(model),
    "output_sha256": None,
    "backend_log_sha256": None,
    "stderr_log_sha256": None,
    "validator": "NOT RUN",
    "human_content_review": "NOT RUN",
    "reason": reason,
    "inference_started": False,
}
target = Path(path)
fd, temporary = tempfile.mkstemp(prefix=f".{target.name}.", dir=target.parent)
try:
    with os.fdopen(fd, "w", encoding="utf-8") as stream:
        json.dump(payload, stream, indent=2, sort_keys=True)
        stream.write("\n")
        stream.flush()
        os.fsync(stream.fileno())
    os.chmod(temporary, 0o600)
    os.replace(temporary, target)
finally:
    if os.path.exists(temporary):
        os.unlink(temporary)
PY
  printf 'Private GPU preflight evidence: %s\n' "$evidence" >&2
}

devices="$("$runner" --list-devices 2>&1)" || fail "could not enumerate llama.cpp devices"
printf '%s\n' "$devices"
if [[ -n "$requested_device" ]]; then
  device="$requested_device"
  if ! awk -v device="$device" '{ name = $1; sub(/:$/, "", name); if (name == device) found = 1 } END { exit !found }' <<<"$devices"; then
    write_preflight_evidence "requested GPU device unavailable; inference not started" "$devices"
    fail "GPU device '$device' is unavailable; no CPU fallback was started"
  fi
else
  device="$(awk '$1 ~ /^(Vulkan|CUDA|ROCm|HIP|Metal|OpenCL|SYCL|MUSA)[[:alnum:]_.-]*:?$/ { name = $1; sub(/:$/, "", name); print name; exit }' <<<"$devices")"
  if [[ -z "$device" ]]; then
    if [[ -d /sys/class/drm/renderD128 && ! -e /dev/dri/renderD128 ]]; then
      write_preflight_evidence "host DRM node exists but is not exposed to this process; inference not started" "$devices"
      fail "host DRM render device exists at /sys/class/drm/renderD128 but /dev/dri/renderD128 is not exposed to this process; expose the GPU device or run outside the sandbox; no CPU fallback was started"
    fi
    write_preflight_evidence "llama.cpp enumerated no GPU backend; inference not started" "$devices"
    fail "llama.cpp enumerated no GPU backend device; check host device access; no CPU fallback was started"
  fi
fi

write_evidence() {
  local result="$1" offload_line="" output_path="$output"
  [[ -s "$log" ]] && offload_line="$(grep -Eo 'offloaded [1-9][0-9]*/[1-9][0-9]* layers to GPU' "$log" | tail -n 1 || true)"
  [[ -e "$output" ]] || output_path="$unverified_output"
  python3 - "$evidence" "$result" "$device" "$model" "$output_path" "$log" "$stderr_log" "$offload_line" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile

path, result, device, model, output, backend_log, stderr_log, offload = sys.argv[1:]
def digest(value):
    file = Path(value)
    if not file.is_file():
        return None
    sha = hashlib.sha256()
    with file.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()

payload = {
    "schema_version": 1,
    "suite": "arch_notebook_clinton_qwen_gpu_demo",
    "result": result,
    "device": device,
    "gpu_offload": offload or None,
    "model_sha256": digest(model),
    "output_sha256": digest(output),
    "backend_log_sha256": digest(backend_log),
    "stderr_log_sha256": digest(stderr_log),
    "validator": "bounded structure and source-quote checks passed" if result == "PASS" else "NOT PASSED",
    "human_content_review": "NOT RUN",
}
target = Path(path)
fd, temporary = tempfile.mkstemp(prefix=f".{target.name}.", dir=target.parent)
try:
    with os.fdopen(fd, "w", encoding="utf-8") as stream:
        json.dump(payload, stream, indent=2, sort_keys=True)
        stream.write("\n")
        stream.flush()
        os.fsync(stream.fileno())
    os.chmod(temporary, 0o600)
    os.replace(temporary, target)
finally:
    if os.path.exists(temporary):
        os.unlink(temporary)
PY
}
printf 'Starting Qwen GPU inference on %s. Output and backend log stay private in %s.\n' "$device" "$demo_dir"
"$runner" \
  --model "$model" \
  --file "$prompt" \
  --n-predict 900 \
  --ctx-size 8192 \
  --threads 8 \
  --temperature 0.1 \
  --seed 42 \
  --device "$device" \
  --gpu-layers all \
  --log-file "$log" \
  --no-display-prompt \
  --no-conversation \
  --simple-io \
  >"$output" 2>"$stderr_log" || {
    [[ ! -e "$output" ]] || mv -- "$output" "$unverified_output"
    write_evidence "FAIL"
    fail "inference failed; inspect private backend log $log and stderr log ${output%.json}.stderr.log; any response is retained as $unverified_output"
  }

if ! grep -Eq 'offloaded [1-9][0-9]*/[1-9][0-9]* layers to GPU' "$log"; then
  mv -- "$output" "$unverified_output"
  write_evidence "FAIL"
  fail "backend log did not confirm nonzero GPU layer offload; unverified private output retained at $unverified_output; no result is accepted"
fi
runner_dir="$(dirname -- "${BASH_SOURCE[0]}")"
if [[ -x "$runner_dir/arch-notebook-validate-clinton-qwen-gpu-output" ]]; then
  validator=("$runner_dir/arch-notebook-validate-clinton-qwen-gpu-output")
elif [[ -r "$runner_dir/validate-clinton-qwen-gpu-output.py" ]]; then
  validator=(python3 "$runner_dir/validate-clinton-qwen-gpu-output.py")
else
  mv -- "$output" "$unverified_output"
  write_evidence "FAIL"
  fail "the private result validator is not installed; unverified private output retained at $unverified_output"
fi
"${validator[@]}" --output "$output" --pages-dir "$demo_dir" "${pages[@]}" || {
    mv -- "$output" "$unverified_output"
    write_evidence "FAIL"
    fail "structured output or quote validation failed; unverified private output retained at $unverified_output"
  }
write_evidence "PASS"
printf 'Inference and bounded structure/quote checks passed. Human review is still required:\n  %s\n  %s\n' "$output" "$log"
