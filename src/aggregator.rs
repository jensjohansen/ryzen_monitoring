// src/aggregator.rs
// File: aggregator.rs
// Purpose: Combine collected metrics into a snapshot for rendering and export.
// Changelog:
//   - 2026‑02‑01: Added file header and documentation comments.
// License: MIT

use serde::Serialize;
use crate::collectors::{CpuMetrics, IgpuMetrics, NpuMetrics, ProcessMap};

/// A complete snapshot of system metrics.
///
/// This struct aggregates optional CPU, iGPU, NPU metrics and the process mapping.
/// It is serializable to JSON for export and used by the UI renderer.
#[derive(Debug, Serialize, Default)]
pub struct Snapshot {
    /// CPU metrics, if collected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<CpuMetrics>,
    /// iGPU metrics, if collected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub igpu: Option<IgpuMetrics>,
    /// NPU metrics, if collected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub npu: Option<NpuMetrics>,
    /// Mapping of processes to resources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_map: Option<ProcessMap>,
}
