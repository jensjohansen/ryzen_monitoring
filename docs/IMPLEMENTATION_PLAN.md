# IMPLEMENTATION PLAN – ryzen‑monitor

## Overview
The implementation is broken into three logical layers that map directly to the design described in `DESIGN.md`:
1. **Collectors** – thin wrappers around existing system tools.
2. **Aggregator & Process Mapper** – merges data and attributes utilisation to processes.
3. **UI Renderer & CLI** – presents a live, top‑like interface and handles user interaction.

## Step‑by‑Step Plan
### 1. Project scaffolding
- Create a new Python package `ryzen_monitor` under `npu_monitoring/`.
- Add `setup.cfg`/`pyproject.toml` to build a pip‑installable wheel.
- Declare runtime dependencies: `rich>=13.0`, `psutil`, `lsof` (system), `amdsmi` (optional), and ensure `xrt-smi` is on the PATH.

### 2. Implement Collectors
- **xrt_collector.py**
  - Function `collect_xrt()` runs `xrt‑smi examine -r telemetry -f JSON` via `subprocess.run`.
  - Detect device generation (`device_type` field) and normalise the JSON schema to a common dict:
    ```python
    {"util": <%>, "power": <W>, "temp": <C>, "hwctx": <int>}
    ```
- **igpu_collector.py**
  - Try `amdgpu_top -b 1` (batch mode) and parse the CSV‑like output.
  - Fallback to sysfs reads for utilisation, VRAM total/used, temperature, power.
- **cpu_collector.py**
  - Use `psutil.cpu_percent(percpu=True)`, `psutil.virtual_memory()`, and optional `psutil.sensors_temperatures()`.
- **process_mapper.py**
  - Run `lsof /dev/accel` and `lsof /dev/dri/card0` to obtain PID lists.
  - For each PID, query `psutil.Process(pid).cpu_percent()`.
  - Distribute NPU/iGPU utilisation proportionally among the PIDs that hold the device file.

### 3. Aggregator
- Create `aggregator.py` with a `Snapshot` dataclass containing fields for CPU, iGPU, NPU and a list of `ProcessInfo` objects.
- `aggregate()` calls each collector, merges the data, and attaches process‑level breakdown.
- Provide a `to_json()` method for the export feature.

### 4. UI Renderer
- Implement `ui.py` using the `rich.live` API.
- Layout:
  - Header with hostname and refresh interval.
  - Three horizontal bars: CPU, iGPU, NPU (colored progress bars).
  - Table of top N processes (configurable, default 10) showing PID, command, %CPU, %iGPU, %NPU.
- Keyboard handling: `q` quits, `p` pauses, `r` forces immediate refresh.
- Add `--output json|csv` flag to dump the current snapshot and exit.

### 5. CLI entry point
- In `__main__.py` parse arguments (`argparse`): `--interval`, `--no-cpu`, `--no-igpu`, `--no-npu`, `--output`.
- Initialise the UI loop, calling `aggregator.aggregate()` at the requested interval.
- Ensure graceful degradation: if a collector raises `FileNotFoundError` or returns empty, hide that section.

### 6. Testing
- **Unit tests** for each collector using mocked subprocess output (store sample JSON/CSV fixtures in `tests/fixtures`).
- **Integration test** on a real node (mts03) to verify that the UI renders without error and that process mapping matches `lsof` output.
- **Performance test**: run the tool for 30 s and assert CPU usage < 5 % (measure with `psutil` inside the test).

### Coding Standards & Review Checklist

- **Business‑first naming**: all identifiers describe what they represent (e.g., `cpu`, `igpu`, `process_map`).
- **File header**: each source file starts with a comment block containing purpose, changelog, and license.
- **Public API docs**: `pub` structs and functions have `///` doc comments explaining the business value.
- **Style**: `snake_case` for Rust identifiers, `clippy` linting with no warnings, no suppressed warnings.
- **Automated docs**: `cargo doc` generates HTML docs from the comments.
- **Command‑line help**: provided automatically by `clap`.

## Testing Strategy

1. **Unit tests** for each collector:
   - Mock `sysinfo` data using the `sysinfo` crate's test utilities or by providing a stub implementation.
   - Mock `xrt‑smi` output with a fixture JSON file.
   - Mock sysfs reads by creating temporary files in a test directory and overriding the paths via environment variables (future improvement).
   - Verify that the returned structs contain the expected fields and types.
2. **Integration test**:
   - Build the binary with `cargo build --release` and run it with `--output json`.
   - Parse the JSON and assert that required top‑level keys (`cpu`, `igpu`, `npu`, `process_map`) are present when the corresponding collectors are enabled.
3. **Performance test**:
   - Run the tool for 30 s in a test harness and assert that the process’ own CPU usage stays below 5 %.
4. **CI pipeline** (GitHub Actions):
   - `cargo test` for unit/integration tests.
   - `cargo clippy -- -D warnings` to enforce lint‑free code.
   - Build the release binary.

These sections are now part of the implementation plan and will be reflected in the article notes.

- Update `README.md` with installation (`pip install .`), usage examples, and troubleshooting (missing `xrt‑smi`, permission issues).
- Add a `docs/` folder with the three markdown files already created (PRD, DESIGN, IMPLEMENTATION PLAN).

### 8. Release
- Tag the repository `v0.1.0` and publish the wheel to the internal PyPI.
- Provide a short demo video (optional) showing the tool monitoring a quicktest run.

### 9. Deployment & Installation

- **Short‑term testing**: copy the release binary to the target node (e.g., `scp target/release/rymon johnk@mts03:/tmp/rymon`) and run it directly from `/tmp/rymon`. This avoids modifying the system and allows quick iteration.
- **Long‑term production**: install the binary to a standard location such as `/usr/local/bin/rymon` and optionally create a systemd service (`/etc/systemd/system/rymon.service`) to start it on boot and manage restarts.
- **Versioning**: tag releases (`v0.1.0`, `v0.1.1`, …) and push the tag; deployment scripts can fetch the binary from the GitHub release assets.

### 10. Public website & article

- Enable **GitHub Pages** for the repository (use the `gh-pages` branch or the `docs/` folder) to host a static site.
- Publish the Medium/LinkedIn article link and a short project overview, installation instructions, and generated `cargo doc` HTML.
- Add a `README.md` badge linking to the live site.

---
**No time estimates are included** as per your request; the plan lists concrete deliverables and ordering of work.

---

## Sign-off / completion status

This plan originally described a Python implementation (`rich`, `psutil`). The current implementation is in Rust. The high-level layers (collectors/aggregator/UI) remain aligned, but some steps are superseded.

- Collectors (CPU/iGPU/NPU)
  - Status: Partial
    - CPU snapshot implemented via `sysinfo`
    - iGPU sysfs utilization/VRAM implemented with auto-detection
    - NPU telemetry ingestion implemented via `xrt-smi` JSON file output; summary fields included
    - Not yet: temperature/power fields; normalized schema

- Aggregator & process mapper
  - Status: Partial
    - Implemented: `process_map` with FD holder process list
    - Not yet: per-process CPU/iGPU/NPU % attribution

- UI renderer & CLI
  - Status: Partial
    - Implemented: live TUI loop with interval and quit handling; snapshot `--output json`
    - Not yet: CSV export; progress bars; pause/refresh keys

- Testing & CI
  - Status: Met (unit tests exist; `cargo clippy -- -D warnings` enforced)

- Deployment
  - Status: Met (short-term `/tmp/rymon` and long-term `/usr/local/bin/rymon` workflows tested on multiple nodes)
