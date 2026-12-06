//! NVIDIA GPU usage, temperature and VRAM via NVML (`nvml-wrapper`).
//!
//! If there is no NVIDIA driver/GPU, `GpuSampler::new` returns an error with the reason and the
//! app keeps running with GPU = N/A. Individual readings that fail become `None` (logged once).

use nvml_wrapper::{enum_wrappers::device::TemperatureSensor, Nvml};

use super::gpu_power::GpuPower;
use crate::model::GpuSnapshot;

const MB: u64 = 1024 * 1024;

pub struct GpuSampler {
    nvml: Nvml,
    name: String,
    /// Windows power state of the GPU; `None` if the device could not be found via SetupAPI.
    power: Option<GpuPower>,
    was_on: Option<bool>,
    /// Last error per reading, so each distinct failure is logged once, not every second.
    last_err: [Option<String>; 3],
}

impl GpuSampler {
    pub fn new() -> Result<Self, String> {
        let nvml = Nvml::init().map_err(|e| format!("NVML not available ({e}); no NVIDIA driver?"))?;
        let count = nvml.device_count().map_err(|e| format!("NVML device count failed: {e}"))?;
        if count == 0 {
            return Err("NVML found no NVIDIA GPU".into());
        }
        let name = nvml
            .device_by_index(0)
            .and_then(|d| d.name())
            .map_err(|e| format!("NVML cannot open GPU 0: {e}"))?;
        if count > 1 {
            tracing::info!("{count} NVIDIA GPUs found; showing GPU 0 ({name})");
        }
        tracing::info!("GPU: {name} via NVML");
        let power = GpuPower::find_nvidia();
        if power.is_none() {
            tracing::warn!("NVIDIA power state not readable; NVML will be polled even when the GPU is idle");
        }
        Ok(Self {
            nvml,
            name,
            power,
            was_on: None,
            last_err: Default::default(),
        })
    }

    pub fn sample(&mut self) -> GpuSnapshot {
        let powered_on = self.power.as_ref().and_then(|p| p.is_on());
        if powered_on != self.was_on {
            match powered_on {
                Some(true) => tracing::info!("NVIDIA GPU powered on"),
                Some(false) => tracing::info!("NVIDIA GPU powered off (power saving); skipping NVML while off"),
                None => tracing::warn!("NVIDIA GPU power state unknown"),
            }
            self.was_on = powered_on;
        }
        let mut snap = GpuSnapshot {
            name: self.name.clone(),
            powered_on,
            usage_pct: None,
            temp_c: None,
            vram_used_mb: None,
            vram_total_mb: None,
        };
        if powered_on == Some(false) {
            // Off = no load, no heat, no meaningful readings. Don't touch NVML (it could wake it).
            return snap;
        }
        // Fetched per tick: a `Device` borrows `Nvml`, and the lookup is cheap.
        let device = match self.nvml.device_by_index(0) {
            Ok(d) => d,
            Err(e) => {
                log_once(&mut self.last_err[0], "GPU device", Some(e.to_string()));
                return snap;
            }
        };

        let usage = device.utilization_rates();
        snap.usage_pct = usage.as_ref().ok().map(|u| u.gpu as f32);
        log_once(&mut self.last_err[0], "GPU usage", usage.err().map(|e| e.to_string()));

        // 0 °C is what NVML reports for a GPU that is (going) off: not a real reading.
        let temp = device.temperature(TemperatureSensor::Gpu).map_err(|e| e.to_string()).and_then(|t| {
            if t == 0 { Err("NVML reported 0 °C (GPU powering down?)".to_string()) } else { Ok(t) }
        });
        snap.temp_c = temp.as_ref().ok().map(|t| *t as f32);
        log_once(&mut self.last_err[1], "GPU temperature", temp.err());

        match device.memory_info() {
            Ok(m) => {
                snap.vram_used_mb = Some(m.used / MB);
                snap.vram_total_mb = Some(m.total / MB);
                log_once(&mut self.last_err[2], "GPU memory", None);
            }
            Err(e) => log_once(&mut self.last_err[2], "GPU memory", Some(e.to_string())),
        }
        snap
    }
}

/// Logs when an error appears or changes, and once when it clears.
fn log_once(slot: &mut Option<String>, what: &str, err: Option<String>) {
    if *slot == err {
        return;
    }
    match &err {
        Some(e) => tracing::warn!("{what}: N/A ({e})"),
        None => tracing::info!("{what}: readable again"),
    }
    *slot = err;
}
