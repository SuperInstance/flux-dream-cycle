//! A priority task list with retries, recurrence, and deadlines.

use crate::task::{Task, TaskPriority, TaskState, CANCELLED, COMPLETED, FAILED, PENDING, RUNNING};

/// A priority task list. Linear scans throughout: every operation is
/// `O(number of tasks)`. Error strings are `&'static str` values:
/// `"task not found"`, `"task not pending"`, `"task not running"`,
/// `"cannot cancel"`.
pub struct Scheduler {
    /// All tasks ever added, in insertion order (nothing is removed).
    pub tasks: Vec<Task>,
    next_id: u32,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    /// An empty scheduler; the first id handed out is 1.
    pub fn new() -> Self {
        Scheduler {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    /// Add a `PENDING` task with 3 retries and return its id.
    ///
    /// `deadline = 0` means no deadline. `interval` is only enforced by
    /// [`next_ready`](Self::next_ready). Ids increase by one per call
    /// (overflow after `u32::MAX` adds panics in debug builds).
    pub fn add(
        &mut self,
        name: &str,
        priority: TaskPriority,
        deadline: u64,
        recurring: bool,
        interval: u64,
    ) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let now = 0; // caller can update created if needed
        self.tasks.push(Task {
            id,
            name: name.to_string(),
            state: PENDING,
            priority,
            created: now,
            started: 0,
            deadline,
            retries_left: 3,
            recurring,
            recurr_interval: interval,
            last_completed: 0,
            run_count: 0,
        });
        id
    }

    /// The task with this id, if any.
    pub fn find(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    /// The most urgent `PENDING` task (smallest priority number; ties go to
    /// the earliest added). Ignores `recurr_interval`; see
    /// [`next_ready`](Self::next_ready). Does not change any state.
    pub fn next(&self) -> Option<&Task> {
        self.tasks
            .iter()
            .filter(|t| t.state == PENDING)
            .min_by_key(|t| t.priority)
    }

    /// Like [`next`](Self::next), but skips a recurring task that has
    /// completed at least once (via [`complete_at`](Self::complete_at)) and
    /// whose `last_completed + recurr_interval > now`.
    pub fn next_ready(&self, now: u64) -> Option<&Task> {
        self.tasks
            .iter()
            .filter(|t| t.state == PENDING)
            .filter(|t| {
                !(t.recurring
                    && t.run_count > 0
                    && t.last_completed.saturating_add(t.recurr_interval) > now)
            })
            .min_by_key(|t| t.priority)
    }

    /// `PENDING → RUNNING` at tick `now` (recorded in `started`).
    ///
    /// # Errors
    /// `"task not found"`, or `"task not pending"` if the task is in any
    /// other state.
    pub fn start_at(&mut self, id: u32, now: u64) -> Result<(), &'static str> {
        self.start(id)?;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            t.started = now;
        }
        Ok(())
    }

    /// `RUNNING → COMPLETED` (or back to `PENDING` if recurring) at tick
    /// `now` (recorded in `last_completed`).
    ///
    /// # Errors
    /// `"task not found"`, or `"task not running"`.
    pub fn complete_at(&mut self, id: u32, now: u64) -> Result<(), &'static str> {
        self.complete(id)?;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            t.last_completed = now;
        }
        Ok(())
    }

    /// `PENDING → RUNNING`; sets `started` to 0 (use
    /// [`start_at`](Self::start_at) to record a time).
    ///
    /// # Errors
    /// `"task not found"`, or `"task not pending"`.
    pub fn start(&mut self, id: u32) -> Result<(), &'static str> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("task not found")?;
        if task.state != PENDING {
            return Err("task not pending");
        }
        task.state = RUNNING;
        task.started = 0; // placeholder
        Ok(())
    }

    /// `RUNNING → COMPLETED`, or `RUNNING → PENDING` for a recurring task;
    /// increments `run_count` and sets `last_completed` to 0 (use
    /// [`complete_at`](Self::complete_at) to record a time).
    ///
    /// # Errors
    /// `"task not found"`, or `"task not running"`.
    pub fn complete(&mut self, id: u32) -> Result<(), &'static str> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("task not found")?;
        if task.state != RUNNING {
            return Err("task not running");
        }
        task.last_completed = 0;
        task.run_count += 1;
        if task.recurring {
            task.state = PENDING;
        } else {
            task.state = COMPLETED;
        }
        Ok(())
    }

    /// Record a failed run: `RUNNING → PENDING` with one retry used, or
    /// `RUNNING → FAILED` when no retries are left. With the default 3
    /// retries a task runs at most 4 times.
    ///
    /// # Errors
    /// `"task not found"`, or `"task not running"`.
    pub fn fail(&mut self, id: u32) -> Result<(), &'static str> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("task not found")?;
        if task.state != RUNNING {
            return Err("task not running");
        }
        if task.retries_left > 0 {
            task.retries_left -= 1;
            task.state = PENDING;
        } else {
            task.state = FAILED;
        }
        Ok(())
    }

    /// Set any task that is not `COMPLETED` or `CANCELLED` to `CANCELLED`
    /// (including `RUNNING` and `FAILED` ones).
    ///
    /// # Errors
    /// `"task not found"`, or `"cannot cancel"` for a completed or
    /// already-cancelled task.
    pub fn cancel(&mut self, id: u32) -> Result<(), &'static str> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("task not found")?;
        if task.state == COMPLETED || task.state == CANCELLED {
            return Err("cannot cancel");
        }
        task.state = CANCELLED;
        Ok(())
    }

    /// Tasks with a deadline (`deadline > 0`), `now > deadline` (strict),
    /// and state other than `COMPLETED`/`CANCELLED` — so `FAILED` tasks
    /// are included.
    pub fn overdue(&self, now: u64) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|t| {
                t.state != COMPLETED && t.state != CANCELLED && t.deadline > 0 && now > t.deadline
            })
            .collect()
    }

    /// All tasks in `state`, in insertion order.
    pub fn by_state(&self, state: TaskState) -> Vec<&Task> {
        self.tasks.iter().filter(|t| t.state == state).collect()
    }
}
