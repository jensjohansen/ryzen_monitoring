# DESIGN – ryzen‑monitor

## High‑level Architecture
```mermaid
graph TD
    Collectors[Data Collectors] --> Aggregator[Aggregator]
    Aggregator --> UI[UI Renderer]
```
* **Collectors** – thin wrappers that invoke the underlying tools (or Python APIs) and return structured dictionaries.
* **Aggregator** – merges per‑component data, correlates processes via open file descriptors (`lsof /dev/accel`, `/dev/dri/card0`).
* **UI Renderer** – refreshes a terminal screen with tables/graphs.

## Data Flow
1. **Collect** – each collector runs (subprocess or API) and returns JSON‑compatible data.
2. **Map processes** – `lsof` output is parsed; utilisation is split proportionally among PIDs that hold the device file.
3. **Aggregate** – combine CPU, iGPU, NPU metrics into a single snapshot.
4. **Render** – UI updates at the configured interval.
5. **Export** – optional JSON/CSV dump of the snapshot.

## Component Details
### XRT Collector
* Command: `xrt‑smi examine -r telemetry -f JSON`.
* Parses fields: `utilization`, `power`, `temperature`, `hwctxs`.
* Handles Phoenix vs Strix JSON schema differences by detecting `device_type`.

### iGPU Collector
* Preferred: `amdgpu_top -b 1` (batch mode) or direct sysfs reads:
  * `/sys/class/drm/card0/device/gpu_busy_percent`
  * `/sys/class/drm/card0/device/mem_info_vram_total`
  * `/sys/class/drm/card0/device/mem_info_vram_used`
* Optional ROCm `amdsmi` Python API for richer metrics.

### CPU Collector
* Uses `psutil` – `cpu_percent(interval=None)`, `virtual_memory()`, `sensors_temperatures()`.

### Process Mapper
* `lsof /dev/accel` → NPU‑using PIDs.
* `lsof /dev/dri/card0` → iGPU‑using PIDs.
* CPU PIDs are all running processes; utilisation split by `cpu_percent` per PID.

### UI Renderer
* Implemented with the `rich` library (Live tables, progress bars, colour).  Fallback to `curses` if `rich` unavailable.
* Keyboard shortcuts: `q` quit, `p` pause, `r` refresh now.

## Extensibility
* New collectors can be added by implementing a `collect()` function returning a dict.
* Export plugins can write to Prometheus, InfluxDB, etc.
* **Experimental**: Implement the core in **Rust** for a leaner binary and to gain Rust experience while keeping the same functionality.

---

## Implementation status (sign-off)

- Collectors/Aggregator/UI layering
  - Status: Met (Rust modules `collectors`, `aggregator`, `ui` exist and match the described separation)

- XRT collector command and schema handling
  - Status: Partial
    - Implemented: `xrt-smi examine ... -f JSON -o <file>` ingestion (XRT 2.21 behavior)
    - Not yet: normalization into a small schema (`util/power/temp/hwctxs`) and Phoenix vs Strix schema normalization

- iGPU collector approach
  - Status: Partial
    - Implemented: sysfs reads for utilization and VRAM; auto-detect `card*` exposing `gpu_busy_percent`
    - Not yet: optional `amdgpu_top` parsing; temperature/power; optional ROCm API

- Process mapping
  - Status: Partial
    - Implemented: `lsof`-based FD holder listing; `process_map.processes[]` contains PID/command and NPU/iGPU flags
    - Not yet: proportional splitting of utilization among PIDs; CPU per-process attribution

- UI renderer
  - Status: Partial
    - Implemented: TUI refresh loop with tables; `q`/`Esc` to quit
    - Not yet: progress bars and richer keyboard controls (`p`, `r`)

---
*Design decisions are documented to aid future contributors and to keep the implementation simple, dependency‑light, and portable across Ryzen AI generations.*
