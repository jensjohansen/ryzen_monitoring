# NPU Monitoring with XRT

The primary tool for NPU monitoring is the `xrt-smi` command‑line utility, part of the AMD Ryzen AI Software platform.  Python bindings (`pyxrt`) exist, but the simplest approach is to invoke `xrt-smi` from a script and parse its JSON output.

```python
import subprocess, json

def get_npu_metrics():
    try:
        result = subprocess.run(
            ["xrt-smi", "examine", "-r", "telemetry", "-f", "JSON"],
            capture_output=True, text=True, check=True
        )
        data = json.loads(result.stdout)
        # Example: print utilisation, power, temperature
        print("NPU telemetry:", data)
    except FileNotFoundError:
        print("xrt-smi not found – ensure Ryzen AI is installed and on PATH")
    except subprocess.CalledProcessError as e:
        print(f"xrt-smi error: {e.stderr}")
    except json.JSONDecodeError:
        print("Failed to decode JSON from xrt-smi output")
```

*Notes*
- Power reporting is only available on newer Strix devices; Phoenix (HX 370) may omit it.
- The JSON schema differs between Phoenix and Strix – consult `xrt-smi --help` for the exact fields.

## iGPU Monitoring
- `amdgpu_top` provides a TUI with utilisation, memory, temperature, and power.
- For scriptable access, read sysfs entries such as `/sys/class/drm/card0/device/gpu_busy_percent`.
- The `amdsmi` Python library (part of ROCm) can also expose these metrics.

## CPU Monitoring
- Use the cross‑platform `psutil` library:

```python
import psutil, time
print("CPU %", psutil.cpu_percent(interval=1))
print("Mem %", psutil.virtual_memory().percent)
```

## Integrated Solution
Combine the three sources into a single dashboard (e.g., using `rich` or a lightweight Flask endpoint) to visualise CPU, iGPU, and NPU utilisation together.

**References**
- AMD Ryzen AI docs: `xrt-smi` – https://ryzenai.docs.amd.com/en/latest/xrt_smi.html
- AMD ROCm docs: `amdsmi` Python API.
- Official Ryzen AI 1.7 release notes for NPU telemetry improvements.
