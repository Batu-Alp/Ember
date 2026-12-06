//! Tauri commands callable from the frontend.

use tauri::State;

use crate::{model::Snapshot, state::AppState};

/// Ring buffer contents (oldest first). Used to backfill the UI when the window is shown.
#[tauri::command]
pub fn get_history(state: State<'_, AppState>) -> Vec<Snapshot> {
    state.history()
}
