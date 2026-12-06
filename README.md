# Ember

**A lightweight Windows desktop app that shows why your laptop is heating up.**

Ember shows what is loading your machine right now: CPU and GPU load, GPU temperature, and the
apps behind them. It explains this in plain language and is built to stay out of the way: Ember
itself uses about half a percent of the CPU.

![Ember dashboard](docs/screenshot.png)

> **Status:** early development (v0.x). Ember is built in phases; the table below shows what works
> today. Windows 10/11 only.

## Features

| Feature | Status |
|---|---|
| CPU load: total, per thread, per process | ✅ Available |
| "What is using your computer" table, grouped by app or per process | ✅ Available |
| Plain-language summary ("CPU load is light; biggest user: chrome") | ✅ Available |
| Ember's own CPU cost, shown live | ✅ Available |
| NVIDIA GPU load, temperature and video memory | ✅ Available |
| GPU usage per app, with the GPU it runs on (Intel / NVIDIA) | ✅ Available |
| Detects when Optimus has switched the NVIDIA GPU off | ✅ Available |
| 5-minute history graph | 🚧 Planned (v0.4) |
| System tray, close-to-tray, temperature alerts, settings | 🚧 Planned (v0.5) |
| CPU temperature (optional, needs admin) | 🚧 Planned (v0.6) |

**No fake numbers.** If a value can't be read, Ember shows **N/A** and writes the reason to its
log. It never shows a placeholder or a guess.

## How it measures

| Value | Source | Notes |
|---|---|---|
| CPU load (total, per thread) | [`sysinfo`](https://crates.io/crates/sysinfo) | Sampled once per second. |
| CPU load per process | `sysinfo` | Divided by the number of logical processors, so 100 % means the whole CPU, as in Task Manager. |
| GPU load, temperature, video memory | NVIDIA NVML ([`nvml-wrapper`](https://crates.io/crates/nvml-wrapper)) | First NVIDIA GPU. Without an NVIDIA driver, the GPU card shows N/A. |
| GPU power state | Windows device manager (`DEVPKEY_Device_PowerData`) | Read every second, without waking the GPU. |
| GPU load per process | Windows performance counter `\GPU Engine(*)\Utilization Percentage` | Aggregated the way Task Manager does it (see below). Covers every GPU, including integrated Intel graphics. |
| Memory per process | `sysinfo` (working set) | Includes memory shared between processes, so it reads higher than Task Manager's default "private working set" column. |

### GPU usage per app

Windows reports GPU activity per process *and per engine* (3D, copy, video decode, …). Ember adds
up the engines of the same type for each process and GPU, then takes the busiest one. That is the
same number Task Manager shows in its GPU column. GPU names come from DXGI. One counter query
covers all processes, so the cost doesn't grow with the number of running apps.

### Laptops with two GPUs (NVIDIA Optimus)

On Optimus laptops Windows switches the NVIDIA GPU **completely off** when nothing needs it. In
that state NVML can't report real values: it returns 0 °C and errors. Ember therefore checks the
GPU's power state first and does not call NVML while the GPU is off. The GPU card then shows
**Off · Power saving**: the GPU is idle and producing no heat. Ember's polling does not keep the GPU
awake. When it was woken on purpose, it powered off again within about 3 seconds with Ember
running.

### CPU sampling

CPU usage is computed from two samples one second apart. Ember takes a warm-up sample at start-up,
so its first reading is real, but a process that has just started shows 0 % for its first second.

## Compatibility

Ember is not tied to a particular laptop. It detects the hardware at start-up and shows **N/A**,
with an explanation, for anything the machine can't provide:

| Your machine | What you get |
|---|---|
| Any Intel or AMD CPU, any number of cores | CPU load, per thread and per app |
| NVIDIA GPU (laptop or desktop) | GPU load, temperature, video memory |
| NVIDIA Optimus laptop | The above, plus "Off · Power saving" while Windows has the NVIDIA GPU switched off |
| AMD or Intel graphics only | GPU card shows N/A (NVIDIA only for now); per-app GPU usage still works for every GPU |
| Windows in any language | Works. Performance counters are looked up by their English names, which Windows supports in every language. |
| Small screens (e.g. 1366×768) | The window shrinks to fit the screen |

To see how Ember behaves without some data sources, turn them off with the `EMBER_DISABLE`
environment variable:

```powershell
$env:EMBER_DISABLE = "nvml"                 # as on a machine without an NVIDIA GPU
$env:EMBER_DISABLE = "nvml,gpu-process"     # also without per-app GPU counters
npm run tauri dev
```

So far Ember has been tested on one machine (Acer Nitro, i5-9300H, GTX 1050 + Intel UHD 630,
Windows 10 22H2) and with the switches above. Reports from other hardware are welcome.

## Requirements

- Windows 10 (1709 or later) or Windows 11, 64-bit
- [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)
  (preinstalled on Windows 11 and most up-to-date Windows 10 machines)

To build from source you also need:

- [Rust](https://rustup.rs/) (stable, MSVC toolchain) and the Visual Studio C++ Build Tools
- [Node.js](https://nodejs.org/) 20.19+ or 22.12+

See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for details.

## Build and run

```powershell
git clone <this repository>
cd ember
npm install

npm run tauri dev                   # development build with hot reload
npm run tauri dev -- --release      # optimized build; use this to judge Ember's own CPU cost
npm run tauri build                 # installer in src-tauri/target/release/bundle/nsis/
```

Run the Rust tests and lints:

```powershell
cd src-tauri
cargo test
cargo clippy --all-targets
```

## Checking the numbers

Ember is meant to agree with the tools you already trust:

| In Ember | Compare with |
|---|---|
| CPU load | Task Manager → Performance → CPU |
| Load per thread | Task Manager → Performance → CPU → right-click the graph → *Change graph to → Logical processors* |
| "By app" table | Task Manager → Processes tab |
| "By process" table | Task Manager → Details tab, sorted by CPU |
| GPU load, temperature, video memory | NitroSense or your vendor's tool, Task Manager → Performance → GPU (NVIDIA), `nvidia-smi` |
| GPU column and GPU name | Task Manager → Details, with the *GPU* and *GPU engine* columns enabled (right-click a column header → *Select columns*) |
| "Ember itself uses …" | Task Manager → Details: `ember.exe` plus its `msedgewebview2.exe` processes |

Note that `nvidia-smi` wakes a sleeping NVIDIA GPU just to answer, so right after you run it Ember
will briefly show the GPU as on.

Small differences are normal:

- **CPU load:** Task Manager's Performance tab uses a turbo-aware counter. Performance Monitor's
  `\Processor(_Total)\% Processor Time` is the neutral reference.
- **GPU load:** NVML measures the share of time the GPU was running work, while Task Manager shows
  its busiest engine. The two usually agree, but not exactly.

## Performance

Ember samples once per second on a single background thread. It only sends data to the window
while the window is visible. The window updates only the values that changed, and it has no
animations.

Measured on an Intel Core i5-9300H (4 cores / 8 threads) with a GTX 1050, release build, window
open, three 60-second averages:

- **0.42–0.58 % CPU** in total, including the WebView2 helper processes that draw the window
- 12–30 ms of work per sample on the background thread (CPU, GPU and per-process GPU together)

Ember logs its own average cost every 60 seconds, so you can check it on your machine. Use a
release build (`npm run tauri dev -- --release`) when you judge it; debug builds are noticeably
slower.

## Logs

`%LOCALAPPDATA%\com.ember.monitor\logs\ember.log`

Every unavailable value (N/A) has a log line that says why. Set `RUST_LOG=debug` for more detail.

## Project layout

```
src/                     Frontend (vanilla TypeScript + Vite)
  main.ts                Wires backend events to the UI
  api.ts, types.ts       Typed Tauri calls; types mirror the Rust model
  ui/                    Summary, CPU and GPU cards, process table
src-tauri/               Backend (Rust, Tauri 2)
  src/model.rs           Snapshot data model sent to the UI
  src/state.rs           Shared state: 5-minute ring buffer
  src/commands.rs        Commands callable from the UI
  src/sampler/           1-second sampling loop and the individual samplers:
    cpu.rs               CPU and processes (sysinfo)
    gpu.rs               NVIDIA GPU (NVML)
    gpu_power.rs         NVIDIA GPU power state (on/off)
    gpu_process.rs       GPU usage per process (performance counters)
    rank.rs              Picks the top apps/processes by CPU and by GPU
docs/                    Screenshots
PLAN.md                  Development phases, design decisions and measurements
CHANGELOG.md             Release notes
```

## Known limitations

- **Windows only.**
- **Only the first NVIDIA GPU** is shown in the GPU card. AMD GPUs and Intel graphics have no
  card yet, but they do appear in the per-app GPU column.
- **CPU temperature is not available yet.** Windows offers no safe, unprivileged way to read it,
  so it will come as an optional add-on that needs administrator rights.
- **Memory** per app counts memory shared between processes (see above).

## Roadmap

Development happens in phases, one minor version each. The plan, design decisions and
measurement notes are in [PLAN.md](PLAN.md); release notes are in [CHANGELOG.md](CHANGELOG.md).

## Contributing

- Each phase or feature is developed on its own branch and merged into `main` through a pull
  request after it has been tested on real hardware.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/)
  (`feat:`, `fix:`, `docs:`, `chore:` …).
- Versions follow [Semantic Versioning](https://semver.org/), and releases are tagged `vX.Y.Z`.

## License

[MIT](LICENSE)
