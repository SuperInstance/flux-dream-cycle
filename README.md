# flux-dream-cycle

An in-memory priority task list with retries, recurrence and deadlines, plus sleep-cycle state machinery (dream states, circadian phases, memory consolidation, a dream journal, and a concept-association graph) for agents that alternate work with consolidation. No clock, no threads, no persistence: time is caller-supplied ticks.

```toml
[dependencies]
flux-dream-cycle = "0.1.1"
```

## Why it exists

What should an agent do next, and what should it consolidate while idle? The scheduler half answers the first question with a deliberately small model: five named priorities, three retries, optional recurrence and deadlines. The sleep half is a state machine and bookkeeping for the second. It is not a job queue (no workers, no async, no storage), not a cron (intervals are ticks, enforced only by `next_ready`), and not a neuroscience model: circadian constants are fixed and illustrative, not fitted to data. Earlier documentation claimed six priority levels including DEFERRED — DEFERRED is a *state* constant no scheduler method sets or reads; there are five named priorities. For tile scheduling in the PLATO fleet see [plato-tile-priority](https://github.com/SuperInstance/plato-tile-priority); for trust decay see [flux-trust](https://github.com/SuperInstance/flux-trust).

## Theory

Priorities are `i32`, **lower = more urgent**: CRITICAL 0, HIGH 1, NORMAL 2, LOW 3, BACKGROUND 4 (any i32 accepted). States: PENDING 0, RUNNING 1, COMPLETED 2, FAILED 3, CANCELLED 4, DEFERRED 5 (caller-assigned only).

- **Selection.** `next()` returns the most urgent PENDING task, ties to earliest added; it changes no state and ignores recurrence intervals. `next_ready(now)` additionally skips a recurring task completed at least once via `complete_at` with `last_completed + recurr_interval > now`.
- **Lifecycle.** `start`/`start_at`: PENDING → RUNNING. `complete`: RUNNING → COMPLETED, or back to PENDING if recurring; `run_count` increments. `fail`: RUNNING → PENDING with `retries_left` decremented (starts at 3), or FAILED when none remain — so a task runs at most 4 times. `cancel`: PENDING/RUNNING → CANCELLED. Illegal transitions return `Err` with a static string (`"task not found"`, `"task not pending"`, `"task not running"`, `"cannot cancel"`), never panic.
- **Deadlines.** `deadline = 0` means none. `overdue(now)` lists unfinished tasks with `0 < deadline < now` (check the boundary in `tests/textbook_invariants.rs`).
- **Sleep states.** `DreamState` (Awake, LightSleep, DeepSleep, Rem, …) with a fixed transition graph: `can_transition_to` is the adjacency test, `DreamStateMachine::transition` enforces it and returns `Err` on illegal moves. `CircadianRhythm::standard()` maps hour-of-day to phases; `target_state_at(2.0)` is DeepSleep. `try_phase_at` returns `None` outside covered hours; `phase_at` panics only on an empty phase list (never for `standard()`).
- **Consolidation and association.** `MemoryConsolidator` decays strengths and forgets below threshold by importance class; critical memories survive repeated consolidation (pinned). `CreativeEngine` is an undirected concept graph: `find_bridge(a, b)` is a shortest path (`None` if disconnected), `spread_activation` diffuses along edges with depth bound.

All operations are linear scans: O(number of tasks/concepts). Nothing is ever removed from `Scheduler::tasks`.

## Worked example

```rust
use flux_dream_cycle::scheduler::Scheduler;
use flux_dream_cycle::task::{CRITICAL, HIGH, NORMAL, RUNNING};

let mut s = Scheduler::new();
s.add("navigate", HIGH, 500, false, 0);
s.add("heartbeat", NORMAL, 0, true, 60);
let crit = s.add("respond", CRITICAL, 10, false, 0);
assert_eq!(s.next().unwrap().id, crit);
s.start(crit).unwrap();
assert_eq!(s.by_state(RUNNING).len(), 1);
s.complete(crit).unwrap();
assert_eq!(s.overdue(1000).len(), 1); // navigate, deadline 500
```

Note the module paths: `Scheduler` and the priority/state constants are **not** re-exported at the crate root (an earlier README example imported them from the root and did not compile).

## API guide

`scheduler::Scheduler` (`add -> u32` ids from 1, `find -> Option<&Task>`, `next`, `next_ready`, `start/start_at`, `complete/complete_at`, `fail`, `cancel`, `overdue`, `by_state`), `task::{Task, constants}`, `state_machine::{DreamState, DreamStateMachine}`, `circadian::CircadianRhythm`, `memory::{MemoryConsolidator, Importance}`, `journal::{DreamJournal, DreamTag, Vividness}`, `creative::CreativeEngine`, `transition::{TransitionManager, TransitionProtocol}`. Fallible ops return `Result<_, &'static str>` or `Result<_, String>` (journal/creative); lookups return `Option`.

## Honest limitations

No persistence, concurrency, clock, or execution — the caller runs tasks. Ids overflow after u32::MAX adds (debug panic). `created`/`started` are 0 unless the `_at` variants or direct field writes set them. Circadian/memory constants are illustrative. Linear scans throughout; fine for hundreds of tasks, not millions.

## Interconnections

flux-trust (periodic decay as BACKGROUND tasks), flux-evolve (recurring cycles), plato-tile-priority (fleet tile analogue). Shared seam: tick time (`u64`) and task ids (`u32`) owned by the caller.

## Not this? Look next

- Need actual job execution, async, or durability? Use a real queue (e.g. tokio + a store); this crate only decides order.
- Need calendar/cron scheduling? Intervals here are ticks, not wall time.

## Goes with

Recipe: caller tick loop → `next_ready(now)` → `start_at(id, now)` → run → `complete_at`/`fail`; on idle ticks, `DreamStateMachine` advance + `MemoryConsolidator::consolidate(tick)` + `DreamJournal::record`.

## Help improve / expand

- Re-export `Scheduler` and constants at crate root (additive) in `src/lib.rs`; pin root imports in a doctest. Done = `cargo test --doc` green.
- Deadline-aware tie-breaking in `next()` behind a new method; pin equal-priority order in `tests/textbook_invariants.rs`.

## References

Internal FLUX fleet design; sleep-state names follow standard polysomnography staging (N1/N2/N3/REM) in simplified form.

## License

MIT.
