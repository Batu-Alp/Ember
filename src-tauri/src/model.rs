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
    /// `None` = no NVIDIA GPU / NVML unavailable (filled in Phase 3).
    pub gpu: Option<GpuSnapshot>,
    /// Top processes (Phase 2: top 10 by CPU; Phase 3: top 10 CPU ∪ top 10 GPU).
    pub processes: Vec<ProcessSample>,
    /// Same data grouped by executable name (like Task Manager's Processes tab), top 10 by CPU.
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
    /// `None` = per-process GPU not available (filled in Phase 3).
    pub gpu_pct: Option<f32>,
    pub mem_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppGroup {
    /// Executable name, e.g. `chrome.exe`.
    pub name: String,
    /// Sum over all processes of this app, share of the whole machine, 0..100.
    pub cpu_pct: f32,
    /// `None` until per-process GPU is available (Phase 3).
    pub gpu_pct: Option<f32>,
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
