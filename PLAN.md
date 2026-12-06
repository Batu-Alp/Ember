# Ember — phase plan and progress

This file tracks the phase plan, the design decisions and progress. See [README.md](README.md) for an overview.

## Progress
| Phase | Scope | Status |
|---|---|---|
| 1 | Plan | ✅ approved 2026-12-06 |
| 2 | Skeleton: Tauri 2 app + sampler (CPU %, per-core, top processes via sysinfo), plain text UI | ✅ tested by user, committed on `main` |

### Phase 2 notes
- **Measured self-cost** (release build, window visible, 60 s average): **0.58 % CPU**, 7 processes (Ember + WebView2). One sample takes about 40 ms, almost all of it the sysinfo process refresh.
- **Memory:** sysinfo reports working set *including shared pages*, summed over the WebView2 processes. It reads higher than Task Manager's "Memory (private working set)" column. Decide in Phase 4 whether to switch to private bytes.
- **sysinfo 0.40 API notes:**
  - `System::new*()` returns `Result`.
  - `Cpu::usage()`.
  - `CpuRefreshKind::with_usage()`.
  - The per-process % is multiplied by the core count internally, so we divide.
- **UI redesign** (requested after Phase 2; part of Phase 4 pulled forward):
  - A summary sentence, a CPU card (load, bar, temp N/A plus the reason, per-thread bars), and a GPU card (N/A plus the reason).
  - The table has **By app** (grouped by exe name, `Snapshot.apps`) and **By process** views.
  - UI language: **English** (user's choice).
  - The uPlot graph is still Phase 4.
- **Phase 3 input:** sysinfo 0.40 has a `gpu` feature with `Process::gpu_usage()`. Check how it computes this on Windows (PDH? which aggregation?) before writing our own `gpu_process.rs`.
| 3 | GPU via NVML + per-process GPU via PDH | ✅ built on `phase-3-gpu`, awaiting user test |
| 4 | Frontend: gauges, sortable process table, uPlot 5-minute graph | ⏳ |
| 5 | Tray, close-to-tray, threshold notifications, config + settings | ⏳ |
| 6 | CPU temperature sidecar (.NET + LHM), elevation, N/A fallback | ⏳ |
| 7 | README: build/run, admin/sidecar, known limits | ⏳ |

### Phase 3 notes
- **sysinfo's `gpu` feature was rejected.** It adds one PDH counter per process and *sums* across all engines and adapters, so it doesn't match Task Manager. Our `gpu_process.rs` uses one wildcard counter: sum per (pid, adapter, engine type), then max. Adapter names come from DXGI (LUID → description). Spot-checked against `Get-Counter` with the same aggregation; the numbers matched.
- **Optimus (risk 1), measured:**
  - When idle, the GTX 1050 sits in **D3 (off)**. NVML then returns 0 °C and "internal driver error" for load.
  - `gpu_power.rs` reads the PnP power state (`DEVPKEY_Device_PowerData`) each tick and **skips NVML while the card is off**. The UI shows "Off · Power saving".
  - A 0 °C reading is always treated as N/A.
  - Test: `nvidia-smi` woke the card, and it went back to D3 within about 3 s with Ember running, so Ember doesn't keep it awake.
  - **Not tested here:** NVML values while the GPU is genuinely busy (needs a game or 3D load).
- **Self-cost:**
  - The dashboard first measured 1.6–2.2 %. Removing CSS transitions, updating table rows in place, and only writing changed text/width/class brought it to **0.42–0.58 %** (3 × 60 s, release, window visible).
  - The sampler takes 12–30 ms per tick.
- `SensorStatus` (`get_status` + `status` event) carries the N/A reasons to the UI.

## Decisions (agreed in Phase 1)
1. **Sidecar transport: named pipe, not stdout.**
   - Ember creates `\\.\pipe\ember-cputemp-<random>` and launches the sidecar with `ShellExecuteEx("runas")`.
   - The sidecar writes one JSON line per second and exits when the pipe breaks.
   - The exe is bundled via `externalBin`.
   - Cost: one UAC prompt per launch while the toggle is on. A scheduled task to avoid the prompt is post-v1.
2. **Process list = top 10 by CPU ∪ top 10 by GPU** (at most 20 rows), so the table can sort by either column.
3. **Alert rule** (separate for CPU and GPU):
   - Fire after the temperature stays ≥ threshold for 10 s straight.
   - Then stay silent for 5 minutes.
   - Then re-arm only after the temperature drops below threshold − 3 °C (`rearmDeltaC`).
4. **Self-cost** = the Ember process + its WebView2 descendants. It is shown in the UI and logged.

## Versions (checked 2026-12-06)
- **Rust crates:**
  - tauri 2.13 (`tray-icon`), tauri-build 2.8
  - tauri-plugin-notification 2.8.1, tauri-plugin-single-instance 2.5.5
  - sysinfo 0.40.5, nvml-wrapper 0.13.0
  - windows 0.101
  - serde 1, tracing 0.1.44, tracing-subscriber 0.3.23, tracing-appender 0.2.5, parking_lot 0.13
- **npm:** @tauri-apps/cli and @tauri-apps/api 2.13.0, @tauri-apps/plugin-notification 2.8.1, uplot 1.6.32, vite 7.3, typescript 5.9.3 (not 7.0).
- **.NET:** net8.0 + LibreHardwareMonitorLib 0.9.6. Verify in Phase 6 that it uses PawnIO with no WinRing0 references. PawnIO is a separate, user-installed driver.

## Snapshot model
```rust
Snapshot      { ts_ms, cpu: CpuSnapshot, gpu: Option<GpuSnapshot>, processes: Vec<ProcessSample>, self_usage: SelfUsage }
CpuSnapshot   { usage_pct, per_core_pct: Vec<f32>, temp_c: Option<f32> }
GpuSnapshot   { name, usage_pct: Option<f32>, temp_c: Option<f32>, vram_used_mb: Option<u64>, vram_total_mb: Option<u64> }
ProcessSample { pid, name, cpu_pct /* ÷ logical cores */, gpu_pct: Option<f32>, mem_mb }
SelfUsage     { cpu_pct, mem_mb }
```
The reasons values are missing go in a separate `SensorStatus`. It is emitted as a `status` event when it changes, and logged to `app_log_dir/ember.log`.

## Config
`%APPDATA%\com.ember.monitor\config.json` holds:
`{ "cpuThresholdC": 90, "gpuThresholdC": 85, "sustainSecs": 10, "cooldownSecs": 300, "rearmDeltaC": 3, "cpuTempEnabled": false }`
If the file is missing or broken, Ember uses defaults and logs a warning.

## Risks and how we check them
1. **Optimus wake-up.** Polling NVML may keep the GTX 1050 awake. Phase 3: compare GPU power state and temperature with Ember open and closed. Fix if needed: skip NVML while the dGPU is idle.
2. **CPU % vs Task Manager.** The Performance tab may use "Processor Utility", which is turbo-aware. Perfmon `\Processor(_Total)\% Processor Time` settles disagreements. The first per-process sample is discarded.
3. **PDH GPU Engine cost.** There are many instances. Measure it; fall back to collecting every 2 s if it's too expensive.
4. **Toasts in dev mode.** They may be attributed to PowerShell or missing. Test notifications with the installed build.
5. **PawnIO and anti-cheat.** The sidecar is off by default. Some anti-cheats may flag PawnIO just for being installed.
6. **Sidecar input.** Use a random pipe name and accept a single client. Validate the JSON (0–125 °C).

## Per-phase verification
- **Phase 2:**
  - CPU total ≈ Task Manager → Performance → CPU.
  - Top processes ≈ the Details tab sorted by CPU.
  - Ember's own CPU % below 2 %, measured with `--release`.
- **Phase 3:**
  - GPU %, temp and VRAM ≈ nvidia-smi, NitroSense and Task Manager → GPU 1.
  - Per-process GPU % ≈ the Details "GPU" column.
- **Phase 4:** the graph scrolls, and it fills in from history after the window is hidden and shown again.
- **Phase 5:**
  - `cargo test` passes.
  - Set a low threshold, load the GPU: exactly one toast, then none during the cooldown.
  - The tray tooltip updates while the window is hidden.
- **Phase 6:**
  - Toggle off: no UAC prompt, CPU temp N/A.
  - Toggle on and accept the UAC prompt: within about 2 °C of NitroSense or HWiNFO.
  - Decline the prompt: N/A plus a log line.
