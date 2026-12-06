# Changelog

All notable changes to Ember are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Until 1.0.0, each minor version is one development phase
(see [PLAN.md](PLAN.md)).

## [Unreleased]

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
