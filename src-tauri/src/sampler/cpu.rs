//! CPU total, per-core and per-process usage via `sysinfo`.

use std::collections::HashMap;

use sysinfo::{CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

use crate::model::{AppGroup, CpuSnapshot, ProcessSample, SelfUsage};

const TOP_N: usize = 10;

pub struct CpuSampler {
    sys: System,
    logical_cores: f32,
    self_pid: Option<Pid>,
}

pub struct CpuReading {
    pub cpu: CpuSnapshot,
    pub top: Vec<ProcessSample>,
    pub apps: Vec<AppGroup>,
    pub self_usage: SelfUsage,
}

impl CpuSampler {
    /// Creates the sampler and takes the first (warm-up) reading. sysinfo computes usage as a
    /// diff between two refreshes, so the first useful reading is the next `sample()` call.
    pub fn new() -> Result<Self, String> {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing().with_usage()),
        )
        .map_err(|e| format!("sysinfo init failed: {e:?}"))?;

        let logical_cores = sys.cpus().len();
        if logical_cores == 0 {
            return Err("sysinfo reported 0 logical CPUs".into());
        }
        refresh_processes(&mut sys);

        let self_pid = sysinfo::get_current_pid()
            .map_err(|e| tracing::warn!("cannot get own PID, self-usage will be 0: {e:?}"))
            .ok();

        Ok(Self {
            sys,
            logical_cores: logical_cores as f32,
            self_pid,
        })
    }

    pub fn sample(&mut self) -> CpuReading {
        self.sys.refresh_cpu_usage();
        refresh_processes(&mut self.sys);

        let cpu = CpuSnapshot {
            usage_pct: self.sys.global_cpu_usage(),
            per_core_pct: self.sys.cpus().iter().map(|c| c.usage()).collect(),
            temp_c: None, // Phase 6 (sidecar). Never faked.
        };

        let procs = self.sys.processes();
        let mut all: Vec<ProcessSample> = procs
            .iter()
            // PID 0 = "System Idle Process": its "usage" is idle time, not load.
            .filter(|(pid, _)| pid.as_u32() != 0)
            .map(|(pid, p)| ProcessSample {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu_pct: p.cpu_usage() / self.logical_cores,
                gpu_pct: None, // Phase 3 (PDH).
                mem_mb: p.memory() / (1024 * 1024),
            })
            .collect();
        let apps = group_by_app(&all);

        all.sort_unstable_by(|a, b| b.cpu_pct.total_cmp(&a.cpu_pct));
        all.truncate(TOP_N);

        let self_usage = self.self_usage();
        CpuReading {
            cpu,
            top: all,
            apps,
            self_usage,
        }
    }

    /// Ember process + all descendants (WebView2 browser/renderer/GPU processes).
    fn self_usage(&self) -> SelfUsage {
        let mut usage = SelfUsage {
            cpu_pct: 0.0,
            mem_mb: 0,
            process_count: 0,
            sample_ms: 0.0,
        };
        let Some(root) = self.self_pid else {
            return usage;
        };
        let procs = self.sys.processes();

        let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
        for (pid, p) in procs {
            if let Some(parent) = p.parent() {
                children.entry(parent).or_default().push(*pid);
            }
        }

        let mut stack = vec![root];
        let mut mem_bytes = 0u64;
        while let Some(pid) = stack.pop() {
            if let Some(p) = procs.get(&pid) {
                usage.cpu_pct += p.cpu_usage() / self.logical_cores;
                mem_bytes += p.memory();
                usage.process_count += 1;
            }
            if let Some(kids) = children.get(&pid) {
                // Guard against PID reuse cycles: a child never equals the root.
                stack.extend(kids.iter().filter(|k| **k != root));
            }
        }
        usage.mem_mb = mem_bytes / (1024 * 1024);
        usage
    }
}

/// Groups processes by executable name (case-insensitive), sums CPU and memory, returns top N by CPU.
fn group_by_app(procs: &[ProcessSample]) -> Vec<AppGroup> {
    let mut groups: HashMap<String, AppGroup> = HashMap::new();
    for p in procs {
        let g = groups
            .entry(p.name.to_lowercase())
            .or_insert_with(|| AppGroup {
                name: p.name.clone(),
                cpu_pct: 0.0,
                gpu_pct: None,
                mem_mb: 0,
                process_count: 0,
            });
        g.cpu_pct += p.cpu_pct;
        g.mem_mb += p.mem_mb;
        g.process_count += 1;
    }
    let mut apps: Vec<AppGroup> = groups.into_values().collect();
    apps.sort_unstable_by(|a, b| b.cpu_pct.total_cmp(&a.cpu_pct).then(b.mem_mb.cmp(&a.mem_mb)));
    apps.truncate(TOP_N);
    apps
}

fn refresh_processes(sys: &mut System) {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );
}
