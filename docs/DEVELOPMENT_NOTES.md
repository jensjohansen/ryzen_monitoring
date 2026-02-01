# Development notes – ryzen_monitoring (rymon)

## Overview
These notes capture every step we take while building the `rymon` monitoring tool. They will be used when writing the Medium/LinkedIn article and to ensure reproducibility.

## Repository setup
- Created repository `ryzen_monitoring` under `amd-tools/ryzen_monitoring`.
- Initialized Git, added remote `https://github.com/jensjohansen/ryzen_monitoring.git`.
- Added `.gitignore` with `/target` to exclude Cargo build artifacts.
- Added `README.md` describing project layout and next steps.
- Moved all documentation (PRD, DESIGN, IMPLEMENTATION_PLAN, research notes) into `docs/`.

## Development environment
- Working on Windows laptop using WSL (Ubuntu 24.04). No AMD hardware required for compilation.
- Installed Rust toolchain (`rustup`, `cargo`).
- Verified that `cargo build --release` produces a Linux binary (`target/release/rymon`).
- Plan to cross‑compile if needed, but native WSL build works for target nodes.

## Implementation plan (high‑level)
1. **Collectors**
   - XRT: invoke `xrt‑smi` via `std::process::Command` and parse JSON with `serde_json`.
   - iGPU: read sysfs files (`gpu_busy_percent`, `mem_info_vram_total`, `mem_info_vram_used`).
   - CPU: use `sysinfo` crate for CPU % per core, memory, temperature.
   - Process mapping: parse `lsof` output or read `/proc/<pid>/fd` to associate PIDs with `/dev/accel` and `/dev/dri/card0`.
2. **Aggregator** – combine metrics into a snapshot struct.
3. **UI Renderer** – use `tui`/`crossterm` (or `rich` if we switch back to Python) to display live bars and a process table.
4. **Export** – `--output json|csv` flag writes the current snapshot.
5. **Testing** – run on 8945HS nodes (`mts01`, `mts02`, `mts03`) first, then HX 370 nodes (`llai01`, `llai02`, `llai03`).
6. **Documentation** – keep this file updated with each change, then copy relevant sections into the final article.

## Next steps (as of 2026‑02‑01)
- Add Rust source files (`src/main.rs`, modules for collectors, aggregator, UI).
- Write unit tests for each collector using mocked `xrt‑smi` JSON.
- Deploy binary to `mts01` and verify basic output.
- Record any issues, fixes, and performance numbers here.

---

## Testing on mts03 (short‑term)

- Copied the release binary to `/tmp/rymon` via `scp`.
- Initial run required `--no-npu` because NPU collection failed (see observations below).
- Received JSON output showing CPU usage (~4.4 %), memory (~37 %), and zeroed iGPU metrics.
- No runtime errors; the binary executed correctly under the node's glibc 2.39.

```json
{
  "cpu": {
    "overall": 4.4444447,
    "per_core": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    "temperature": null,
    "memory_percent": 37.401627
  },
  "igpu": {
    "utilization": 0,
    "vram_total": 0,
    "vram_used": 0,
    "temperature": null,
    "power": null
  },
  "process_map": {
    "npu_pids": [],
    "igpu_pids": [],
    "cpu_pids": []
  }
}
```

**Observations**
- The binary runs without needing additional libraries on the node.
- iGPU metrics are zero because the node does not expose a discrete GPU.
- NPU collection initially failed because:
  - `xrt-smi` was installed at `/opt/xilinx/xrt/bin/xrt-smi` but not available in `PATH` for non-interactive `ssh host "cmd"` sessions.
  - On XRT 2.21, `xrt-smi examine -f JSON` requires `-o <file>`; it does not print JSON to stdout, so parsing stdout fails with `expected value at line 1 column 1`.

**Fixes applied**
- Added `/opt/xilinx/xrt/bin` to the system-wide `PATH` via `/etc/environment` so non-interactive SSH sessions can resolve `xrt-smi`.
- Updated the NPU collector to invoke `xrt-smi examine -r all -f JSON -o <tmpfile>` and parse the JSON file.

**Result after fixes**
- Running `/tmp/rymon --output json` on `mts03` now includes an `npu` section with JSON data from `xrt-smi`.

**Fallback verification**
- Verified that `rymon` still prints a JSON snapshot even when `xrt-smi` is not available in `PATH`.
- Example test:
  - Run with a constrained PATH: `env PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/usr/games /tmp/rymon --output json`
  - Result: JSON output is produced; stderr contains a clear message: `npu collector failed: xrt-smi not found in PATH...`

## Permanent installation

- Updated `README.md` with a recommended permanent install location: `/usr/local/bin/rymon`.
- Installed on `mts03`:
  - `sudo install -m 0755 /tmp/rymon /usr/local/bin/rymon`
  - Verified `/usr/local/bin/rymon --output json` runs.
- Installed on `llai03`:
  - `scp target/release/rymon johnk@llai03:/tmp/rymon`
  - `ssh -t johnk@llai03 "sudo install -m 0755 /tmp/rymon /usr/local/bin/rymon"`
  - Note: `sudo` requires a TTY on `llai03`, so non-interactive SSH without `-t` fails.

**Node differences observed**
- On `mts03`, NPU telemetry is available when `xrt-smi` is present in PATH.
- On `llai03`, NPU telemetry was not available (stderr reported missing `xrt-smi` in PATH), which is expected if XRT is not installed or not configured on the node.
- On both nodes, iGPU sysfs utilization was reported as unavailable when `/sys/class/drm/card0/device/gpu_busy_percent` is missing.

## Metrics improvements verification

- Built and deployed an updated `rymon` with:
  - iGPU sysfs auto-detection (`/sys/class/drm/card*/device/gpu_busy_percent`)
  - NPU summary fields extracted from `xrt-smi` JSON (`total_columns`, `power_mode`)
  - Process mapping expanded to include `processes[]` entries with `pid`, `command`, and `uses_{npu,igpu}` flags.

**mts03**
- `/usr/local/bin/rymon --output json` now reports:
  - `igpu.vram_total`/`igpu.vram_used` populated (sysfs found on a card that exposes `gpu_busy_percent`).
  - `npu.total_columns=5` and `npu.power_mode=Default`.

**llai03**
- `/usr/local/bin/rymon --output json` reports:
  - `igpu.vram_total`/`igpu.vram_used` populated.
  - NPU missing because `xrt-smi` is not installed/configured on the node (stderr: `xrt-smi not found in PATH`).
  - `process_map.processes` remained empty in the sampled run (no processes holding `/dev/dri/card*` fds at that moment).

**Next steps**
- Add graceful fallback behavior when `xrt-smi` is missing or `xrt-smi` fails (do not hard-fail the whole snapshot).
- Add a short section to README troubleshooting documenting the XRT 2.21 `-o` requirement.

*These notes will be reviewed and expanded throughout the project to form the basis of the public article.*
