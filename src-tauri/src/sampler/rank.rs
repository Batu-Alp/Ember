//! Picks which processes/apps go into a snapshot: top N by CPU ∪ top N by GPU.

use std::collections::{HashMap, HashSet};

use crate::model::{AppGroup, ProcessSample};

pub const TOP_N: usize = 10;

/// Top N by CPU ∪ top N by GPU (at most 2N rows), sorted by CPU descending.
pub fn top_processes(all: &[ProcessSample]) -> Vec<ProcessSample> {
    pick(all, |p| p.cpu_pct, |p| p.gpu_pct, |p| p.pid as u64)
}

/// Groups by executable name (case-insensitive), then top N by CPU ∪ top N by GPU.
/// Group CPU % is the sum of its processes (as in Task Manager's Processes tab); group GPU % is
/// the sum too, capped at 100.
pub fn top_apps(all: &[ProcessSample]) -> Vec<AppGroup> {
    let mut groups: HashMap<String, (AppGroup, f32)> = HashMap::new();
    for p in all {
        let (g, best_gpu) = groups.entry(p.name.to_lowercase()).or_insert_with(|| {
            (
                AppGroup {
                    name: p.name.clone(),
                    cpu_pct: 0.0,
                    gpu_pct: None,
                    gpu_adapter: None,
                    mem_mb: 0,
                    process_count: 0,
                },
                0.0,
            )
        });
        g.cpu_pct += p.cpu_pct;
        g.mem_mb += p.mem_mb;
        g.process_count += 1;
        if let Some(v) = p.gpu_pct {
            g.gpu_pct = Some((g.gpu_pct.unwrap_or(0.0) + v).min(100.0));
            // Label the group with the adapter of its busiest process.
            if v > *best_gpu {
                *best_gpu = v;
                g.gpu_adapter = p.gpu_adapter.clone();
            }
        }
    }
    let apps: Vec<AppGroup> = groups.into_values().map(|(g, _)| g).collect();
    pick(&apps, |a| a.cpu_pct, |a| a.gpu_pct, |a| hash_name(&a.name))
}

fn pick<T: Clone>(
    items: &[T],
    cpu: impl Fn(&T) -> f32,
    gpu: impl Fn(&T) -> Option<f32>,
    key: impl Fn(&T) -> u64,
) -> Vec<T> {
    let mut by_cpu: Vec<&T> = items.iter().collect();
    by_cpu.sort_unstable_by(|a, b| cpu(b).total_cmp(&cpu(a)));

    let mut by_gpu: Vec<&T> = items.iter().filter(|t| gpu(t).is_some_and(|v| v > 0.0)).collect();
    by_gpu.sort_unstable_by(|a, b| gpu(b).unwrap_or(0.0).total_cmp(&gpu(a).unwrap_or(0.0)));

    let mut seen = HashSet::new();
    let mut out: Vec<T> = by_cpu
        .into_iter()
        .take(TOP_N)
        .chain(by_gpu.into_iter().take(TOP_N))
        .filter(|t| seen.insert(key(t)))
        .cloned()
        .collect();
    out.sort_unstable_by(|a, b| cpu(b).total_cmp(&cpu(a)));
    out
}

fn hash_name(name: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    name.to_lowercase().hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, name: &str, cpu: f32, gpu: Option<f32>) -> ProcessSample {
        ProcessSample {
            pid,
            name: name.into(),
            cpu_pct: cpu,
            gpu_pct: gpu,
            gpu_adapter: gpu.map(|_| "GPU".into()),
            mem_mb: 10,
        }
    }

    #[test]
    fn gpu_heavy_process_is_kept_even_with_low_cpu() {
        let mut all: Vec<_> = (0..20).map(|i| p(i, "busy.exe", 10.0 + i as f32, None)).collect();
        all.push(p(999, "game.exe", 0.1, Some(80.0)));
        let top = top_processes(&all);
        assert_eq!(top.len(), TOP_N + 1);
        assert!(top.iter().any(|x| x.pid == 999));
        assert_eq!(top[0].pid, 19); // sorted by CPU
    }

    #[test]
    fn apps_group_case_insensitively_and_sum() {
        let all = vec![
            p(1, "chrome.exe", 2.0, Some(3.0)),
            p(2, "Chrome.exe", 1.5, Some(4.0)),
            p(3, "code.exe", 1.0, None),
        ];
        let apps = top_apps(&all);
        let chrome = apps.iter().find(|a| a.name.eq_ignore_ascii_case("chrome.exe")).unwrap();
        assert_eq!(chrome.process_count, 2);
        assert!((chrome.cpu_pct - 3.5).abs() < 1e-6);
        assert_eq!(chrome.gpu_pct, Some(7.0));
        assert_eq!(apps[0].name.to_lowercase(), "chrome.exe");
    }
}
