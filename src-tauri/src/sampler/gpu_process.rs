//! Per-process GPU % via the PDH counter `\GPU Engine(*)\Utilization Percentage`.
//!
//! Instance names look like `pid_816_luid_0x00000000_0x000109E2_phys_0_eng_0_engtype_3D`.
//! Task Manager's method, which we copy:
//!   1. sum utilization per (pid, adapter, engine type)  (an engine type can have several engines)
//!   2. per pid, take the MAX over (adapter, engine type)
//!
//! One wildcard counter covers all processes, so the cost is one PDH collection per tick.
//! The counter is a rate: the first collection has no values; results start on the next tick.

use std::collections::HashMap;

use windows::core::{w, PCWSTR};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT, PDH_FMT_COUNTERVALUE_ITEM_W,
    PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
};

/// `PDH_FMT_NOCAP100`: don't clamp each instance at 100 (we clamp after aggregating).
const PDH_FMT_NOCAP100: u32 = 0x8000;
const ERROR_SUCCESS: u32 = 0;

/// GPU usage of one process.
#[derive(Debug, Clone)]
pub struct ProcGpu {
    /// 0..100, Task Manager style (busiest engine).
    pub pct: f32,
    /// Adapter that engine belongs to, e.g. "NVIDIA GeForce GTX 1050". `None` if unknown.
    pub adapter: Option<String>,
}

pub struct GpuProcessSampler {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    /// Buffer reused across ticks (u64 for alignment of the item structs).
    buf: Vec<u64>,
    /// "0x00000000_0x000109e2" (lowercase) → adapter description.
    adapters: HashMap<String, String>,
    last_err: Option<String>,
}

// PDH handles are plain handles owned by this struct; it lives on the sampler thread only.
unsafe impl Send for GpuProcessSampler {}

impl GpuProcessSampler {
    pub fn new() -> Result<Self, String> {
        let mut query = PDH_HQUERY::default();
        let mut counter = PDH_HCOUNTER::default();
        unsafe {
            let st = PdhOpenQueryW(PCWSTR::null(), 0, &mut query);
            if st != ERROR_SUCCESS {
                return Err(format!("PdhOpenQuery failed: 0x{st:08X}"));
            }
            let st = PdhAddEnglishCounterW(
                query,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut counter,
            );
            if st != ERROR_SUCCESS {
                PdhCloseQuery(query);
                return Err(format!(
                    "GPU Engine performance counter unavailable: 0x{st:08X} (needs Windows 10 1709+ and a WDDM 2.x driver)"
                ));
            }
            // First collection primes the rate counter.
            PdhCollectQueryData(query);
        }
        let adapters = enumerate_adapters();
        tracing::info!("per-process GPU via PDH; adapters: {:?}", adapters.values().collect::<Vec<_>>());
        Ok(Self {
            query,
            counter,
            buf: Vec::new(),
            adapters,
            last_err: None,
        })
    }

    /// Returns per-PID GPU usage. Processes without GPU activity are absent (treat as 0).
    pub fn sample(&mut self) -> Result<HashMap<u32, ProcGpu>, String> {
        let result = unsafe { self.collect() };
        match &result {
            Err(e) if self.last_err.as_deref() != Some(e) => {
                tracing::warn!("per-process GPU: N/A ({e})");
                self.last_err = Some(e.clone());
            }
            Ok(_) if self.last_err.is_some() => {
                tracing::info!("per-process GPU: readable again");
                self.last_err = None;
            }
            _ => {}
        }
        result
    }

    unsafe fn collect(&mut self) -> Result<HashMap<u32, ProcGpu>, String> {
        let st = unsafe { PdhCollectQueryData(self.query) };
        if st != ERROR_SUCCESS {
            return Err(format!("PdhCollectQueryData failed: 0x{st:08X}"));
        }
        let fmt = PDH_FMT(PDH_FMT_DOUBLE.0 | PDH_FMT_NOCAP100);

        // Ask for the size, grow the buffer, fetch. Retry once if instances appeared in between.
        let mut items = 0u32;
        let mut st = PDH_MORE_DATA;
        for _ in 0..3 {
            let mut size = (self.buf.len() * 8) as u32;
            let ptr = if self.buf.is_empty() {
                None
            } else {
                Some(self.buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W)
            };
            st = unsafe { PdhGetFormattedCounterArrayW(self.counter, fmt, &mut size, &mut items, ptr) };
            if st == PDH_MORE_DATA {
                self.buf.resize((size as usize).div_ceil(8) + 64, 0);
                continue;
            }
            break;
        }
        if st != ERROR_SUCCESS {
            return Err(format!("PdhGetFormattedCounterArray failed: 0x{st:08X}"));
        }

        let entries = unsafe {
            std::slice::from_raw_parts(self.buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W, items as usize)
        };

        // Step 1: sum per (pid, luid, engtype).
        let mut per_engine: HashMap<(u32, String, String), f64> = HashMap::new();
        for item in entries {
            let status = item.FmtValue.CStatus;
            if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
                continue;
            }
            let value = unsafe { item.FmtValue.Anonymous.doubleValue };
            // Skip idle engines and NaN.
            if value.is_nan() || value <= 0.0 {
                continue;
            }
            let name = unsafe { item.szName.to_string() }.unwrap_or_default();
            if let Some((pid, luid, engtype)) = parse_instance(&name) {
                *per_engine.entry((pid, luid, engtype)).or_insert(0.0) += value;
            }
        }

        // Step 2: per pid, max over (adapter, engine type).
        let mut out: HashMap<u32, (f64, String)> = HashMap::new();
        for ((pid, luid, _eng), v) in per_engine {
            let e = out.entry(pid).or_insert((0.0, String::new()));
            if v > e.0 {
                *e = (v, luid);
            }
        }

        if out.values().any(|(_, luid)| !self.adapters.contains_key(luid)) {
            // A new adapter (e.g. dGPU woke up / external GPU). Rare; refresh the names.
            self.adapters = enumerate_adapters();
        }

        Ok(out
            .into_iter()
            .map(|(pid, (v, luid))| {
                (
                    pid,
                    ProcGpu {
                        pct: v.min(100.0) as f32,
                        adapter: self.adapters.get(&luid).cloned(),
                    },
                )
            })
            .collect())
    }
}

impl Drop for GpuProcessSampler {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

/// `pid_816_luid_0x00000000_0x000109E2_phys_0_eng_0_engtype_3D` → (816, "0x00000000_0x000109e2", "3d").
fn parse_instance(name: &str) -> Option<(u32, String, String)> {
    let rest = name.strip_prefix("pid_")?;
    let (pid, rest) = rest.split_once('_')?;
    let pid: u32 = pid.parse().ok()?;
    let rest = rest.strip_prefix("luid_")?;
    let (luid, rest) = rest.split_once("_phys_")?;
    let engtype = rest.split_once("engtype_").map(|(_, t)| t).unwrap_or("");
    Some((pid, luid.to_ascii_lowercase(), engtype.to_ascii_lowercase()))
}

/// LUID (formatted like the PDH instance names) → adapter description, via DXGI.
fn enumerate_adapters() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let factory: IDXGIFactory1 = match unsafe { CreateDXGIFactory1() } {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!("DXGI factory failed, GPU adapter names unknown: {e}");
            return map;
        }
    };
    for i in 0.. {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(i) }) else {
            break;
        };
        if let Ok(desc) = unsafe { adapter.GetDesc1() } {
            let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let name = String::from_utf16_lossy(&desc.Description[..len]);
            let luid = format!(
                "0x{:08x}_0x{:08x}",
                desc.AdapterLuid.HighPart as u32, desc.AdapterLuid.LowPart
            );
            map.insert(luid, name);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::parse_instance;

    #[test]
    fn parses_instance_names() {
        assert_eq!(
            parse_instance("pid_816_luid_0x00000000_0x000109E2_phys_0_eng_0_engtype_3D"),
            Some((816, "0x00000000_0x000109e2".into(), "3d".into()))
        );
        assert_eq!(
            parse_instance("pid_4_luid_0x00000000_0x000109e2_phys_0_eng_7_engtype_"),
            Some((4, "0x00000000_0x000109e2".into(), "".into()))
        );
        assert_eq!(parse_instance("_Total"), None);
    }
}
