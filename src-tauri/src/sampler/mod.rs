//! The single sampler thread: 1 s fixed-rate loop → `Snapshot` → ring buffer → (if visible) event.

mod cpu;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::{model::Snapshot, state::AppState};

pub const INTERVAL: Duration = Duration::from_secs(1);
pub const SNAPSHOT_EVENT: &str = "snapshot";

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

    tracing::info!("CPU temp: N/A (sidecar not implemented yet: Phase 6, and disabled by default)");
    tracing::info!("GPU: N/A (NVML/PDH not implemented yet: Phase 3)");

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
        let mut self_usage = reading.self_usage;
        self_usage.sample_ms = started.elapsed().as_secs_f32() * 1000.0;

        let snap = Snapshot {
            ts_ms: unix_ms(),
            cpu: reading.cpu,
            gpu: None, // Phase 3.
            processes: reading.top,
            apps: reading.apps,
            self_usage,
        };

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
