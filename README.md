# Ember

**A lightweight Windows desktop app that shows why your laptop is heating up.**

Ember shows what is loading your machine right now: CPU and GPU load, temperatures, and the apps
behind them. It explains this in plain language, keeps a short history, and is built to stay out
of the way: the target is under 1–2 % CPU for Ember itself, including the window.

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
| NVIDIA GPU load, temperature and video memory | 🚧 Planned (v0.3) |
| GPU usage per app | 🚧 Planned (v0.3) |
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
| Memory per process | `sysinfo` (working set) | Includes memory shared between processes, so it reads higher than Task Manager's default "private working set" column. |

CPU usage is computed from two samples one second apart. Ember takes a warm-up sample at start-up,
so its first reading is real, but a process that has just started shows 0 % for its first second.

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
| "Ember itself uses …" | Task Manager → Details: `ember.exe` plus its `msedgewebview2.exe` processes |

Small differences in total CPU load are normal. Task Manager's Performance tab uses a
turbo-aware counter. Performance Monitor's `\Processor(_Total)\% Processor Time` is the neutral
reference.

## Performance

Ember samples once per second on a single background thread. It only sends data to the window
while the window is visible. The goal is to stay under 1–2 % CPU in total, counting the WebView2
helper processes that draw the window.

Ember measures this itself: the footer shows its current cost, and the log records the
60-second average. Use a release build (`npm run tauri dev -- --release`) when you judge it;
debug builds are noticeably slower.

## Logs

`%LOCALAPPDATA%\com.ember.monitor\logs\ember.log`

Every unavailable value (N/A) has a log line that says why. Set `RUST_LOG=debug` for more detail.

## Project layout

```
src/                     Frontend (vanilla TypeScript + Vite)
  main.ts                Wires backend events to the UI
  api.ts, types.ts       Typed Tauri calls; types mirror the Rust model
  ui/                    Summary, CPU card, process table
src-tauri/               Backend (Rust, Tauri 2)
  src/model.rs           Snapshot data model sent to the UI
  src/state.rs           Shared state: 5-minute ring buffer
  src/commands.rs        Commands callable from the UI
  src/sampler/           1-second sampling loop and the individual samplers
docs/                    Screenshots
PLAN.md                  Development phases, design decisions and measurements
CHANGELOG.md             Release notes
```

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
