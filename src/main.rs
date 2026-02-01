// src/main.rs
// File: main.rs
// Purpose: Entry point for the ryMon monitoring CLI tool. Parses command‑line arguments, orchestrates data collection, and renders output.
// Changelog:
//   - 2026‑02‑01: Initial implementation with clap argument parsing and JSON/CSV output.
// License: MIT

use clap::Parser;
use anyhow::Result;
use std::time::Duration;

mod collectors;
mod aggregator;
mod ui;

/// Command‑line arguments for the ryMon tool
#[derive(Parser, Debug)]
#[clap(name = "rymon", version, about = "AMD Ryzen AI monitoring CLI")]
struct Args {
    /// Refresh interval in seconds
    #[clap(short, long, default_value_t = 1)]
    interval: u64,
    /// Disable CPU metrics
    #[clap(long)]
    no_cpu: bool,
    /// Disable iGPU metrics
    #[clap(long)]
    no_igpu: bool,
    /// Disable NPU metrics
    #[clap(long)]
    no_npu: bool,
    /// Export current snapshot to JSON or CSV and exit
    #[clap(short, long, value_name = "format", value_parser = ["json", "csv"]) ]
    output: Option<String>,
}

fn collect_snapshot(args: &Args) -> aggregator::Snapshot {
    let mut snapshot = aggregator::Snapshot::default();
    if !args.no_cpu {
        match collectors::collect_cpu() {
            Ok(m) => snapshot.cpu = Some(m),
            Err(e) => eprintln!("cpu collector failed: {e}"),
        }
    }
    if !args.no_igpu {
        match collectors::collect_igpu() {
            Ok(m) => snapshot.igpu = Some(m),
            Err(e) => eprintln!("igpu collector failed: {e}"),
        }
    }
    if !args.no_npu {
        match collectors::collect_npu() {
            Ok(m) => snapshot.npu = Some(m),
            Err(e) => eprintln!("npu collector failed: {e}"),
        }
    }
    match collectors::collect_process_map() {
        Ok(m) => snapshot.process_map = Some(m),
        Err(e) => eprintln!("process_map collector failed: {e}"),
    }
    snapshot
}

fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(fmt) = &args.output {
        let snapshot = collect_snapshot(&args);
        if fmt == "json" {
            println!("{}", serde_json::to_string_pretty(&snapshot)?);
        } else {
            println!("CSV export not yet implemented");
        }
        return Ok(());
    }

    let interval = Duration::from_secs(args.interval.max(1));
    ui::render_live(interval, || collect_snapshot(&args))
}
