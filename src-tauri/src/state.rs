//! Shared application state, managed by Tauri.

use std::collections::VecDeque;

use parking_lot::Mutex;

use crate::model::{SensorStatus, Snapshot};

/// 5 minutes of 1-second samples.
pub const HISTORY_LEN: usize = 300;

pub struct AppState {
    history: Mutex<VecDeque<Snapshot>>,
    status: Mutex<SensorStatus>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            history: Mutex::new(VecDeque::with_capacity(HISTORY_LEN)),
            status: Mutex::new(SensorStatus::default()),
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

    pub fn status(&self) -> SensorStatus {
        self.status.lock().clone()
    }

    /// Stores the new status; returns `true` if it changed.
    pub fn set_status(&self, new: SensorStatus) -> bool {
        let mut s = self.status.lock();
        if *s == new {
            return false;
        }
        *s = new;
        true
    }
}
