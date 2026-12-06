//! The single sampler thread: 1 s fixed-rate loop → `Snapshot` → ring buffer → (if visible) event.

mod cpu;
mod gpu;
mod gpu_power;
mod gpu_process;
mod rank;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::{
    model::{SensorStatus, Snapshot},
    state::AppState,
};

pub const INTERVAL: Duration = Duration::from_secs(1);
pub const SNAPSHOT_EVENT: &str = "snapshot";
pub const STATUS_EVENT: &str = "status";

/// How often to write Ember's own average cost to the log.
const SELF_REPORT_EVERY: u32 = 60;

pub fn spawn(app: AppHandle) {
    std::thread::Builder::new()
        .name("sampler".into())
        .spawn(move || run(app))
        .expect("failed to spawn sampler thread");
}

fn run(app: AppHandle) {
    let mut cpu = match cpu::CpuSampler::new() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("CPU sampler unavailable, sampling disabled: {e}");
            return;
        }
    };

    let mut status = SensorStatus {
        cpu_temp: Some("CPU temperature sensor is not set up yet (coming in a later update).".into()),
        ..Default::default()
    };
    tracing::info!("CPU temp: N/A (sidecar not implemented yet: Phase 6, and disabled by default)");

    // EMBER_DISABLE=nvml,gpu-process turns sources off, to test how Ember behaves on machines
    // without an NVIDIA GPU or without GPU performance counters.
    let disabled = std::env::var("EMBER_DISABLE").unwrap_or_default().to_ascii_lowercase();
    let off = |name: &str| disabled.split(',').any(|s| s.trim() == name);

    let gpu_init = if off("nvml") {
        Err("disabled by EMBER_DISABLE".to_string())
    } else {
        gpu::GpuSampler::new()
    };
    let mut gpu = gpu_init
        .map_err(|e| {
            tracing::warn!("GPU: N/A ({e})");
            status.gpu = Some(
                "No NVIDIA GPU or driver found. GPU load, temperature and video memory are read \
                 from NVIDIA's driver, so they are not available on this computer."
                    .into(),
            );
        })
        .ok();

    let procs_init = if off("gpu-process") {
        Err("disabled by EMBER_DISABLE".to_string())
    } else {
        gpu_process::GpuProcessSampler::new()
    };
    let mut gpu_procs = procs_init
        .map_err(|e| {
            tracing::warn!("per-process GPU: N/A ({e})");
            status.gpu_process = Some(
                "Windows does not provide per-app GPU data on this computer \
                 (needs Windows 10 1709+ and a WDDM 2.x graphics driver)."
                    .into(),
            );
        })
        .ok();
    if let (Some(msg), Some(_)) = (status.gpu.as_mut(), gpu_procs.as_ref()) {
        msg.push_str(" The GPU column in the table below still shows GPU use per app, for every GPU.");
    }
    publish_status(&app, status.clone());

    let mut next = Instant::now() + INTERVAL;
    let mut self_cpu_sum = 0.0f32;
    let mut self_samples = 0u32;

    loop {
        // Fixed-rate schedule: sleep to the next tick; if we fell behind, skip missed ticks.
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            let behind = now - next;
            next += INTERVAL * (behind.as_secs() as u32 + 1);
            continue;
        }
        next += INTERVAL;

        let started = Instant::now();
        let reading = cpu.sample();
        let gpu_snap = gpu.as_mut().map(|g| g.sample());

        let mut all = reading.all;
        if let Some(sampler) = gpu_procs.as_mut() {
            match sampler.sample() {
                Ok(map) => {
                    status.gpu_process = None;
                    for p in &mut all {
                        // No entry = no GPU activity this second.
                        let g = map.get(&p.pid);
                        p.gpu_pct = Some(g.map_or(0.0, |g| g.pct));
                        p.gpu_adapter = g.and_then(|g| g.adapter.clone());
                    }
                }
                Err(e) => status.gpu_process = Some(e),
            }
        }
        let processes = rank::top_processes(&all);
        let apps = rank::top_apps(&all);

        let mut self_usage = reading.self_usage;
        self_usage.sample_ms = started.elapsed().as_secs_f32() * 1000.0;

        let snap = Snapshot {
            ts_ms: unix_ms(),
            cpu: reading.cpu,
            gpu: gpu_snap,
            processes,
            apps,
            self_usage,
        };

        publish_status(&app, status.clone());

        self_cpu_sum += snap.self_usage.cpu_pct;
        self_samples += 1;
        if self_samples == SELF_REPORT_EVERY {
            tracing::info!(
                "self cost (avg over {SELF_REPORT_EVERY}s): {:.2}% CPU, last {} MB in {} processes, last sample took {:.1} ms",
                self_cpu_sum / self_samples as f32,
                snap.self_usage.mem_mb,
                snap.self_usage.process_count,
                snap.self_usage.sample_ms,
            );
            self_cpu_sum = 0.0;
            self_samples = 0;
        }

        app.state::<AppState>().push(snap.clone());

        if window_visible(&app) {
            if let Err(e) = app.emit(SNAPSHOT_EVENT, &snap) {
                tracing::warn!("emit snapshot failed: {e}");
            }
        }
    }
}

/// Stores the status and emits it only when it changed (rare), visible or not.
fn publish_status(app: &AppHandle, status: SensorStatus) {
    if app.state::<AppState>().set_status(status.clone()) {
        if let Err(e) = app.emit(STATUS_EVENT, &status) {
            tracing::warn!("emit status failed: {e}");
        }
    }
}

fn window_visible(app: &AppHandle) -> bool {
    let Some(w) = app.get_webview_window("main") else {
        return false;
    };
    let visible = w.is_visible().unwrap_or(false);
    let minimized = w.is_minimized().unwrap_or(false);
    visible && !minimized
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
