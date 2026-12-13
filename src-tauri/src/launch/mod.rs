//! Starting the editor and the game, and reporting failures (LCH-10).

use std::collections::HashMap;
use std::sync::Mutex;

/// The engine versions whose editor or game is running, counted. Uninstalling one of them is refused. Managed state.
#[derive(Debug, Default)]
pub struct RunningEngines(Mutex<HashMap<String, usize>>);

impl RunningEngines {
    /// Whether a process of `version` is running.
    #[must_use]
    pub fn is_running(&self, version: &str) -> bool {
        self.0
            .lock()
            .is_ok_and(|running| running.get(version).is_some_and(|&n| n > 0))
    }

    /// Records a started process of `version`.
    pub fn started(&self, version: &str) {
        if let Ok(mut running) = self.0.lock() {
            *running.entry(version.to_owned()).or_default() += 1;
        }
    }

    /// Records that a process of `version` exited.
    pub fn exited(&self, version: &str) {
        if let Ok(mut running) = self.0.lock()
            && let Some(n) = running.get_mut(version)
        {
            *n = n.saturating_sub(1);
            if *n == 0 {
                running.remove(version);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_running_processes_per_version() {
        let running = RunningEngines::default();
        assert!(!running.is_running("0.1.0"));
        running.started("0.1.0");
        running.started("0.1.0");
        running.exited("0.1.0");
        assert!(running.is_running("0.1.0"));
        running.exited("0.1.0");
        running.exited("0.1.0");
        assert!(!running.is_running("0.1.0"));
    }
}
