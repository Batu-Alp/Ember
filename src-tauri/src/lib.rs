mod commands;
mod model;
mod sampler;
mod state;

use tauri::Manager;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![commands::get_history, commands::get_status])
        .setup(|app| {
            init_logging(app.handle());
            tracing::info!("Ember {} starting", app.package_info().version);
            if let Some(w) = app.get_webview_window("main") {
                fit_to_screen(&w);
            }
            sampler::spawn(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Ember");
}

/// The default window size (tauri.conf.json) is too tall for small laptop screens such as
/// 1366×768: shrink it to the monitor's work area (minus the taskbar) and center it.
fn fit_to_screen(w: &tauri::WebviewWindow) {
    let (Ok(Some(monitor)), Ok(size)) = (w.current_monitor(), w.outer_size()) else {
        return;
    };
    let area = monitor.work_area().size;
    let max_w = (area.width as f64 * 0.95) as u32;
    let max_h = (area.height as f64 * 0.95) as u32;
    if size.width <= max_w && size.height <= max_h {
        return;
    }
    let new = tauri::PhysicalSize::new(size.width.min(max_w), size.height.min(max_h));
    tracing::info!("window {}x{} does not fit the screen, resizing to {}x{}", size.width, size.height, new.width, new.height);
    let _ = w.set_size(new);
    let _ = w.center();
}

/// Logs to `%LOCALAPPDATA%\com.ember.monitor\logs\ember.log` and to stdout.
/// Override the level with `RUST_LOG`, e.g. `RUST_LOG=ember_lib=debug`.
fn init_logging(app: &tauri::AppHandle) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let stdout = fmt::layer().with_target(false);

    match app.path().app_log_dir() {
        Ok(dir) => {
            let _ = std::fs::create_dir_all(&dir);
            let file = tracing_appender::rolling::never(&dir, "ember.log");
            let (writer, guard) = tracing_appender::non_blocking(file);
            // Keep the guard alive for the whole process so buffered lines get flushed.
            Box::leak(Box::new(guard));
            tracing_subscriber::registry()
                .with(filter)
                .with(stdout)
                .with(fmt::layer().with_ansi(false).with_writer(writer))
                .init();
            tracing::info!("logging to {}", dir.join("ember.log").display());
        }
        Err(e) => {
            tracing_subscriber::registry().with(filter).with(stdout).init();
            tracing::warn!("no log dir, logging to stdout only: {e}");
        }
    }
}
