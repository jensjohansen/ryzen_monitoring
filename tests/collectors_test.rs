// tests/collectors_test.rs
use rymon::collectors::{collect_cpu, collect_igpu, collect_npu, collect_process_map};
use anyhow::Result;

#[test]
fn test_collect_cpu_basic() -> Result<()> {
    let metrics = collect_cpu()?;
    // Basic sanity checks – values should be within realistic ranges
    assert!(metrics.overall >= 0.0 && metrics.overall <= 100.0);
    assert!(!metrics.per_core.is_empty());
    for core in &metrics.per_core {
        assert!(*core >= 0.0 && *core <= 100.0);
    }
    assert!(metrics.memory_percent >= 0.0 && metrics.memory_percent <= 100.0);
    // Temperature may be None on headless CI; just ensure the field exists
    let _ = metrics.temperature;
    Ok(())
}

#[test]
fn test_collect_igpu_basic() -> Result<()> {
    match collect_igpu() {
        Ok(metrics) => {
            // Utilization is a percentage (0‑100)
            assert!(metrics.utilization <= 100);
            // VRAM values are non‑negative
            assert!(metrics.vram_total >= metrics.vram_used);
        }
        Err(e) => {
            // On some systems (e.g., CI or nodes without iGPU sysfs), iGPU metrics are not available.
            // This should be reported as an error rather than silently returning zeros.
            let msg = format!("{e}");
            assert!(msg.to_lowercase().contains("igpu"));
        }
    }
    Ok(())
}

#[test]
fn test_collect_process_map_empty() -> Result<()> {
    // On CI machines lsof may not find any device files, so we expect empty vectors
    let map = collect_process_map()?;
    assert!(map.npu_pids.is_empty());
    assert!(map.igpu_pids.is_empty());
    Ok(())
}

// Note: collect_npu depends on the external `xrt-smi` binary. In CI it may be absent,
// so we only verify that the function returns an error rather than panicking.
#[test]
fn test_collect_npu_missing_binary() {
    let result = collect_npu();
    assert!(result.is_err());
}
