//! Task records and the integer constants for task states and priorities.

/// Task state, one of the constants [`PENDING`], [`RUNNING`],
/// [`COMPLETED`], [`FAILED`], [`CANCELLED`], [`DEFERRED`].
pub type TaskState = i32;
/// Waiting to be picked by `next`.
pub const PENDING: TaskState = 0;
/// Started, not yet completed or failed.
pub const RUNNING: TaskState = 1;
/// Finished (non-recurring tasks only).
pub const COMPLETED: TaskState = 2;
/// Failed with no retries left.
pub const FAILED: TaskState = 3;
/// Cancelled by the caller.
pub const CANCELLED: TaskState = 4;
/// A **state** (not a priority). No `Scheduler` method sets or reads it;
/// callers may assign it to `Task::state` themselves.
pub const DEFERRED: TaskState = 5;

/// Task priority: **lower number = more urgent**. Five named levels,
/// [`CRITICAL`] (0) to [`BACKGROUND`] (4); any `i32` is accepted.
pub type TaskPriority = i32;
/// Most urgent.
pub const CRITICAL: TaskPriority = 0;
/// Urgent.
pub const HIGH: TaskPriority = 1;
/// Default urgency.
pub const NORMAL: TaskPriority = 2;
/// Less urgent.
pub const LOW: TaskPriority = 3;
/// Least urgent named level.
pub const BACKGROUND: TaskPriority = 4;

/// One scheduled task. Times are caller-defined ticks; the scheduler has
/// no clock of its own.
#[derive(Clone, Debug)]
pub struct Task {
    /// Unique id, assigned 1, 2, 3, … by `Scheduler::add`.
    pub id: u32,
    /// Free-form name.
    pub name: String,
    /// Current state (see [`TaskState`]).
    pub state: TaskState,
    /// Priority (see [`TaskPriority`]; lower is more urgent).
    pub priority: TaskPriority,
    /// Creation tick. `Scheduler::add` sets 0; set it yourself if needed.
    pub created: u64,
    /// Tick of the last start: set by `Scheduler::start_at`; `start` sets 0.
    pub started: u64,
    /// Deadline tick; 0 means "no deadline".
    pub deadline: u64,
    /// Remaining retries; `Scheduler::add` sets 3.
    pub retries_left: u32,
    /// If true, completion returns the task to `PENDING`.
    pub recurring: bool,
    /// Minimum ticks between a completion and the next pick, enforced only
    /// by `Scheduler::next_ready` (`next` ignores it).
    pub recurr_interval: u64,
    /// Tick of the last completion: set by `Scheduler::complete_at`;
    /// `complete` sets 0.
    pub last_completed: u64,
    /// Number of successful completions.
    pub run_count: u32,
}
