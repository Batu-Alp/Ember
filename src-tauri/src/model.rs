//! Data model sent to the frontend. Mirrored in `src/types.ts`.
//!
//! Rule: every sensor value that might be unreadable is an `Option`. `None` is shown as "N/A"
//! in the UI; the reason is logged (and, from Phase 3 on, reported via `SensorStatus`).

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Unix time in milliseconds.
    pub ts_ms: u64,
    pub cpu: CpuSnapshot,
    /// `None` = no NVIDIA GPU / NVML unavailable (reason in `SensorStatus::gpu`).
    pub gpu: Option<GpuSnapshot>,
    /// Top 10 by CPU ∪ top 10 by GPU, sorted by CPU.
    pub processes: Vec<ProcessSample>,
    /// Same data grouped by executable name (like Task Manager's Processes tab), top 10 CPU ∪ top 10 GPU.
    pub apps: Vec<AppGroup>,
    /// Ember's own cost: this process + its WebView2 descendants.
    pub self_usage: SelfUsage,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuSnapshot {
    /// Whole-machine CPU usage, 0..100.
    pub usage_pct: f32,
    /// One entry per logical core, 0..100.
    pub per_core_pct: Vec<f32>,
    /// `None` unless the CPU temp sidecar is enabled and fresh (Phase 6).
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuSnapshot {
    pub name: String,
    /// `Some(false)` = switched off by Windows/Optimus to save power (idle, not producing heat);
    /// all readings below are then `None`. `None` = power state unknown.
    pub powered_on: Option<bool>,
    pub usage_pct: Option<f32>,
    pub temp_c: Option<f32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSample {
    pub pid: u32,
    pub name: String,
    /// Share of the whole machine, 0..100 (normalized by logical core count, like Task Manager).
    pub cpu_pct: f32,
    /// Busiest GPU engine of this process, 0..100 (Task Manager's "GPU" column).
    /// `None` = per-process GPU counters unavailable. `Some(0.0)` = no GPU activity.
    pub gpu_pct: Option<f32>,
    /// Adapter that busiest engine belongs to, e.g. "NVIDIA GeForce GTX 1050".
    pub gpu_adapter: Option<String>,
    pub mem_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppGroup {
    /// Executable name, e.g. `chrome.exe`.
    pub name: String,
    /// Sum over all processes of this app, share of the whole machine, 0..100.
    pub cpu_pct: f32,
    /// Sum over the app's processes, capped at 100. `None` = counters unavailable.
    pub gpu_pct: Option<f32>,
    /// Adapter of the app's busiest GPU process.
    pub gpu_adapter: Option<String>,
    pub mem_mb: u64,
    pub process_count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUsage {
    /// Ember + WebView2 children, share of the whole machine, 0..100.
    pub cpu_pct: f32,
    pub mem_mb: u64,
    /// How many processes were counted (Ember + WebView2 helpers).
    pub process_count: u32,
    /// Time the sampler spent building this snapshot, in milliseconds.
    pub sample_ms: f32,
}

/// Why a sensor is N/A. `None` = working. Sent as the `status` event when it changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorStatus {
    pub gpu: Option<String>,
    pub gpu_process: Option<String>,
    pub cpu_temp: Option<String>,
}
