# PRD – ryzen‑monitor

## Purpose
Provide a lightweight, terminal‑based monitoring tool for AMD Ryzen AI systems that shows CPU, iGPU and NPU utilisation, memory usage and per‑process resource attribution. The tool is intended for developers running inference workloads (e.g., Stable Diffusion, LLMs) and needs to expose which Execution Providers (EPs) are active.

## Scope
- **Supported platforms**: Ubuntu 24.04+ with AMD Ryzen AI 1.6.x/1.7.x installed (XRT, amdgpu, ROCm). Works on both Phoenix (HX 370) and Strix (8945HS) devices.
- **Out‑of‑scope**: GUI applications, remote web dashboards, Windows support.

## Functional Requirements
1. **Live view** similar to `top`/`nvtop` with a refresh interval (default 1 s, configurable).
2. **Metrics** displayed:
   - CPU utilisation (overall & per‑core), CPU temperature, memory %.
   - iGPU utilisation, VRAM usage, temperature, power (if available).
   - NPU utilisation, active HW contexts, power/temperature (if reported).
   - Process list with PID, command, and a breakdown of CPU / iGPU / NPU usage per process.
3. **Process‑to‑resource mapping** using file‑descriptor inspection (`lsof /dev/accel`, `/dev/dri/card0`).
4. **Export** current snapshot as JSON/CSV (`--output json|csv`).
5. **Graceful degradation** – if a component is missing (e.g., no NPU), hide its section without error.
6. **Command‑line flags**: `--interval`, `--no‑cpu`, `--no‑igpu`, `--no‑npu`, `--output`.

## Non‑Functional Requirements
- **Performance**: < 5 % additional CPU load at default refresh.
- **Usability**: Color‑coded bars, clear headings, keyboard shortcut `q` to quit.
- **Portability**: Pure Python with optional Curses or Rich; no compiled extensions beyond existing XRT tools.
- **Licensing**: Apache‑2.0 (compatible with AMD’s open‑source components).

## Acceptance Criteria
- Running `ryzen‑monitor` on a node with both iGPU and NPU shows three utilisation bars and a process table.
- The JSON export matches the on‑screen data.
- The tool runs on both `mts03` (Phoenix) and `llai03` (HX 370) without crashes.
- Documentation includes installation steps and example usage.
- **Publish a well‑written article on Medium or LinkedIn** that explains the monitoring challenges for AMD SoCs, the product requirements, and implementation details.
- **Release the project as open source under the MIT license**, ensuring all used libraries are permissively licensed and providing appropriate attribution for any third‑party components.

## Current focus
Our immediate goal is to deliver a reliable monitoring tool that works on both the 8945HS (Strix) and HX 370 (Phoenix) nodes. We will prioritize implementing and validating the monitoring functionality before revisiting any further work on Ryzen AI 1.7.1. This allows us to confirm that our models are efficiently using the SoC resources.

---

## Requirements sign-off (implementation status)

### Functional Requirements

1. Live view similar to `top`/`nvtop` with refresh interval
   - Status: Met (TUI mode implemented; refresh loop uses `--interval`; `q`/`Esc` quits)

2. Metrics displayed
   - CPU utilization (overall & per-core), CPU temperature, memory %
     - Status: Partial (overall/per-core + memory are implemented; temperature may be null on some systems)
   - iGPU utilization, VRAM usage, temperature, power
     - Status: Partial (utilization + VRAM total/used implemented; temperature/power not yet implemented)
   - NPU utilization, active HW contexts, power/temperature
     - Status: Partial (XRT JSON ingestion implemented; summary fields `total_columns` and `power_mode` implemented; utilization/hwctx/power/temp extraction not yet implemented)
   - Process list with PID, command, and breakdown of CPU / iGPU / NPU usage per process
     - Status: Partial (process list shows FD holders with PID/command + iGPU/NPU flags; per-process % attribution not yet implemented)

3. Process-to-resource mapping via FD inspection
   - Status: Partial (`lsof` is used and processes are listed; needs improved robustness/permissions handling and attribution)

4. Export current snapshot as JSON/CSV
   - Status: Partial (JSON implemented; CSV is a placeholder)

5. Graceful degradation
   - Status: Met (collectors may fail; sections are omitted and errors are logged to stderr)

6. Command-line flags
   - Status: Met (`--interval`, `--no-cpu`, `--no-igpu`, `--no-npu`, `--output`)

### Non-Functional Requirements

- Performance < 5% additional CPU
  - Status: Not yet measured/verified
- Usability (color-coded bars, headings, `q` to quit)
  - Status: Partial (clear headings + `q` implemented; no progress bars yet)
- Portability (pure Python)
  - Status: Not met (implementation is Rust)
- Licensing
  - Status: Needs decision (PRD lists Apache-2.0; later acceptance criteria mentions MIT; repo currently uses MIT headers)
