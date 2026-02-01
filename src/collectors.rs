// src/collectors.rs
// File: collectors.rs
// Purpose: Collect system metrics (CPU, iGPU, NPU) and process mappings for the ryMon tool.
// Changelog:
//   - 2026‑02‑01: Added detailed doc comments and clarified error handling.
// License: MIT

use anyhow::Result;
use std::fs;
use std::process::Command;
use sysinfo::{ComponentExt, CpuExt, System, SystemExt};

#[derive(Debug, serde::Serialize)]
pub struct CpuMetrics {
    pub overall: f32,
    pub per_core: Vec<f32>,
    pub temperature: Option<f32>,
    pub memory_percent: f32,
}

pub fn collect_cpu() -> Result<CpuMetrics> {
    let mut sys = System::new_all();
    sys.refresh_all();
    let overall = sys.global_cpu_info().cpu_usage();
    let per_core = sys.cpus().iter().map(|c| c.cpu_usage()).collect();
    let memory_percent = (sys.used_memory() as f64 / sys.total_memory() as f64 * 100.0) as f32;
    // Temperature may not be available on all systems
    let temperature = sys
        .components()
        .iter()
        .find(|c| c.label().to_lowercase().contains("cpu"))
        .map(|c| c.temperature());
    Ok(CpuMetrics {
        overall,
        per_core,
        temperature,
        memory_percent,
    })
}

#[derive(Debug, serde::Serialize)]
pub struct IgpuMetrics {
    pub utilization: u32,
    pub vram_total: u64,
    pub vram_used: u64,
    pub temperature: Option<u32>,
    pub power: Option<u32>,
}

pub fn collect_igpu() -> Result<IgpuMetrics> {
    let drm_root = "/sys/class/drm";
    let mut util_path: Option<String> = None;
    let mut total_path: Option<String> = None;
    let mut used_path: Option<String> = None;

    if let Ok(entries) = fs::read_dir(drm_root) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("card") {
                continue;
            }
            let base = format!("{}/{}/device", drm_root, name);
            let candidate_util = format!("{}/gpu_busy_percent", base);
            if fs::metadata(&candidate_util).is_ok() {
                util_path = Some(candidate_util);
                total_path = Some(format!("{}/mem_info_vram_total", base));
                used_path = Some(format!("{}/mem_info_vram_used", base));
                break;
            }
        }
    }

    let util_path = util_path.ok_or_else(|| {
        anyhow::anyhow!(
            "iGPU sysfs metrics not available (missing {}/card*/device/gpu_busy_percent). Is the AMDGPU driver loaded?",
            drm_root
        )
    })?;

    let total_path = total_path.unwrap();
    let used_path = used_path.unwrap();

    let read_u32 = |p: &str| fs::read_to_string(p).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let read_u64 = |p: &str| fs::read_to_string(p).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    Ok(IgpuMetrics {
        utilization: read_u32(&util_path),
        vram_total: read_u64(&total_path),
        vram_used: read_u64(&used_path),
        temperature: None,
        power: None,
    })
}

#[derive(Debug, serde::Serialize)]
pub struct NpuMetrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_columns: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_mode: Option<String>,
    pub telemetry: serde_json::Value,
}

pub fn collect_npu() -> Result<NpuMetrics> {
    // Invoke xrt-smi and parse JSON output.
    // XRT 2.21 requires JSON output to be written to a file via `-o`.
    let out_path = std::env::temp_dir().join(format!("rymon_xrt_{}.json", std::process::id()));

    let output = Command::new("xrt-smi")
        .args([
            "examine",
            "-r",
            "all",
            "-f",
            "JSON",
            "-o",
            out_path
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("temp output path is not valid UTF-8"))?,
        ])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow::anyhow!(
                    "xrt-smi not found in PATH. Expected /opt/xilinx/xrt/bin/xrt-smi or xrt-smi in PATH. Original error: {e}"
                )
            } else {
                e.into()
            }
        })?;

    if !output.status.success() {
        return Err(anyhow::anyhow!(
            "xrt-smi failed: status={} stderr={} stdout={}",
            output.status,
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        ));
    }

    let json_bytes = fs::read(&out_path)?;
    let json: serde_json::Value = serde_json::from_slice(&json_bytes)?;
    let _ = fs::remove_file(&out_path);

    let (total_columns, power_mode) = json
        .get("devices")
        .and_then(|d| d.get(0))
        .and_then(|dev| dev.get("platforms"))
        .and_then(|p| p.get(0))
        .map(|p0| {
            let cols = p0
                .get("static_region")
                .and_then(|sr| sr.get("total_columns"))
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<u32>().ok());
            let mode = p0
                .get("status")
                .and_then(|st| st.get("power_mode"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            (cols, mode)
        })
        .unwrap_or((None, None));

    Ok(NpuMetrics {
        total_columns,
        power_mode,
        telemetry: json,
    })
}

#[derive(Debug, serde::Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub command: String,
    pub uses_npu: bool,
    pub uses_igpu: bool,
}

#[derive(Debug, serde::Serialize)]
pub struct ProcessMap {
    pub npu_pids: Vec<u32>,
    pub igpu_pids: Vec<u32>,
    pub cpu_pids: Vec<u32>,
    pub processes: Vec<ProcessInfo>,
}

pub fn collect_process_map() -> Result<ProcessMap> {
    let lsof_output = |args: &[String]| -> String {
        let mut cmd = Command::new("lsof");
        for a in args {
            cmd.arg(a);
        }
        cmd.output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default()
    };

    let mut accel_paths: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir("/dev/accel") {
        for entry in entries.flatten() {
            accel_paths.push(entry.path().to_string_lossy().to_string());
        }
    }

    let mut dri_paths: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir("/dev/dri") {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("card") {
                    dri_paths.push(p.to_string_lossy().to_string());
                }
            }
        }
    }

    let npu_lsof = if accel_paths.is_empty() {
        String::new()
    } else {
        lsof_output(&accel_paths)
    };
    let igpu_lsof = if dri_paths.is_empty() {
        String::new()
    } else {
        lsof_output(&dri_paths)
    };

    let mut processes: std::collections::BTreeMap<u32, ProcessInfo> = std::collections::BTreeMap::new();

    let ingest = |text: &str, flag_npu: bool, flag_igpu: bool, processes: &mut std::collections::BTreeMap<u32, ProcessInfo>| {
        for line in text.lines().skip(1) {
            let mut it = line.split_whitespace();
            let cmd = match it.next() {
                Some(v) => v,
                None => continue,
            };
            let pid = match it.next().and_then(|v| v.parse::<u32>().ok()) {
                Some(v) => v,
                None => continue,
            };
            let entry = processes.entry(pid).or_insert_with(|| ProcessInfo {
                pid,
                command: cmd.to_string(),
                uses_npu: false,
                uses_igpu: false,
            });
            entry.uses_npu |= flag_npu;
            entry.uses_igpu |= flag_igpu;
        }
    };

    ingest(&npu_lsof, true, false, &mut processes);
    ingest(&igpu_lsof, false, true, &mut processes);

    let mut npu_pids: Vec<u32> = processes
        .values()
        .filter(|p| p.uses_npu)
        .map(|p| p.pid)
        .collect();
    npu_pids.sort_unstable();

    let mut igpu_pids: Vec<u32> = processes
        .values()
        .filter(|p| p.uses_igpu)
        .map(|p| p.pid)
        .collect();
    igpu_pids.sort_unstable();

    Ok(ProcessMap {
        npu_pids,
        igpu_pids,
        cpu_pids: vec![],
        processes: processes.into_values().collect(),
    })
}
