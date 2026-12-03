use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Idle,
    Running,
    Completed,
    Cancelled,
    Failed,
}
#[derive(Clone, Default, Serialize)]
pub struct Status {
    pub entry: String,
    pub operation: String,
    pub phase: Phase,
    pub completed_bytes: u64,
    pub total_bytes: Option<u64>,
    pub message: String,
}
#[derive(Default)]
pub struct Jobs {
    state: Mutex<(Status, Arc<AtomicBool>)>,
}
static JOBS: OnceLock<Arc<Jobs>> = OnceLock::new();
pub fn shared() -> Arc<Jobs> {
    JOBS.get_or_init(|| Arc::new(Jobs::default())).clone()
}
pub struct Job {
    owner: Arc<Jobs>,
    cancelled: Arc<AtomicBool>,
    finished: bool,
}
impl Jobs {
    pub fn status(&self) -> Status {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .0
            .clone()
    }
    pub fn begin(self: &Arc<Self>, entry: &str, operation: &str) -> Result<Job, String> {
        let mut state = self.state.lock().map_err(|_| "Media job unavailable")?;
        if matches!(state.0.phase, Phase::Running) {
            return Err("A media operation is already running; cancel it or wait".into());
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *state = (
            Status {
                entry: entry.into(),
                operation: operation.into(),
                phase: Phase::Running,
                message: "Starting…".into(),
                ..Status::default()
            },
            cancelled.clone(),
        );
        Ok(Job {
            owner: self.clone(),
            cancelled,
            finished: false,
        })
    }
    pub fn cancel(&self) {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .1
            .store(true, Ordering::SeqCst);
    }
}
impl Job {
    pub fn check(&self) -> Result<(), String> {
        if self.cancelled.load(Ordering::SeqCst) {
            Err("Operation cancelled".into())
        } else {
            Ok(())
        }
    }
    pub fn progress(&self, completed: u64, total: Option<u64>, message: &str) {
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.0.completed_bytes = completed;
        state.0.total_bytes = total;
        state.0.message = message.into();
    }
    pub fn finish(mut self, result: Result<String, String>) {
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.0.phase = if result.is_err() && self.cancelled.load(Ordering::SeqCst) {
            Phase::Cancelled
        } else if result.is_ok() {
            Phase::Completed
        } else {
            Phase::Failed
        };
        state.0.message = result.unwrap_or_else(|error| error);
        self.finished = true;
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if matches!(state.0.phase, Phase::Running) {
            state.0.phase = Phase::Failed;
            state.0.message = "Media worker stopped before completing".into();
        }
    }
}
