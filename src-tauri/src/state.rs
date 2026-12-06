//! Shared application state, managed by Tauri.

use std::collections::VecDeque;

use parking_lot::Mutex;

use crate::model::Snapshot;

/// 5 minutes of 1-second samples.
pub const HISTORY_LEN: usize = 300;

pub struct AppState {
    history: Mutex<VecDeque<Snapshot>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            history: Mutex::new(VecDeque::with_capacity(HISTORY_LEN)),
        }
    }

    pub fn push(&self, snap: Snapshot) {
        let mut h = self.history.lock();
        if h.len() == HISTORY_LEN {
            h.pop_front();
        }
        h.push_back(snap);
    }

    /// Oldest first.
    pub fn history(&self) -> Vec<Snapshot> {
        self.history.lock().iter().cloned().collect()
    }
}
