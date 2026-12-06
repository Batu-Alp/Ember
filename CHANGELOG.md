# Changelog

All notable changes to Ember are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Until 1.0.0, each minor version is one development phase
(see [PLAN.md](PLAN.md)).

## [Unreleased]

## [0.3.0] - 2026-12-06

### Added
- NVIDIA GPU load, temperature and video memory via NVML; the GPU card shows N/A with the reason
  when there is no NVIDIA GPU or driver.
- GPU usage per app and per process from the Windows `GPU Engine` performance counter, aggregated
  like Task Manager, with the GPU each app runs on (Intel / NVIDIA).
- Detection of the NVIDIA GPU being switched off by Optimus: shown as "Off · Power saving", and
  NVML is not called while the GPU is off.
- The process table includes the top apps by GPU as well as by CPU, and can be sorted by either.
- N/A reasons are sent from the backend to the UI.
- `EMBER_DISABLE` environment variable to test Ember without NVML or GPU counters.

### Changed
- The window redraws only values that changed and no longer animates bars. Ember's own CPU cost
  went from about 2 % to about 0.5 %.

### Fixed
- The window no longer opens taller than the screen on small or high-DPI displays.
- Clear explanation instead of a technical error when there is no NVIDIA GPU.

## [0.2.0] - 2026-12-06

### Added
- Tauri 2 desktop app (Rust backend, vanilla TypeScript frontend).
- One sampler thread on a fixed 1-second schedule, keeping the last 5 minutes of samples in memory.
- CPU load: total, per thread, and per process (normalized to the whole CPU, like Task Manager).
- "What is using your CPU" table, grouped by app or listed per process.
- Plain-language summary of the current load and its biggest user.
- Ember's own CPU cost (including its WebView2 helper processes) shown in the window and logged
  every minute.
- Log file at `%LOCALAPPDATA%\com.ember.monitor\logs\ember.log` explaining every unavailable value.
