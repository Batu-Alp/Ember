//! CPU total, per-core and per-process usage via `sysinfo`.

use std::collections::HashMap;

use sysinfo::{CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

use crate::model::{CpuSnapshot, ProcessSample, SelfUsage};

pub struct CpuSampler {
    sys: System,
    logical_cores: f32,
    self_pid: Option<Pid>,
}

pub struct CpuReading {
    pub cpu: CpuSnapshot,
    /// Every process except PID 0, unsorted.
    pub all: Vec<ProcessSample>,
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
        let all: Vec<ProcessSample> = procs
            .iter()
            // PID 0 = "System Idle Process": its "usage" is idle time, not load.
            .filter(|(pid, _)| pid.as_u32() != 0)
            .map(|(pid, p)| ProcessSample {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu_pct: p.cpu_usage() / self.logical_cores,
                gpu_pct: None, // filled in by the sampler from PDH
                gpu_adapter: None,
                mem_mb: p.memory() / (1024 * 1024),
            })
            .collect();
        let self_usage = self.self_usage();
        CpuReading {
            cpu,
            all,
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

fn refresh_processes(sys: &mut System) {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );
}
