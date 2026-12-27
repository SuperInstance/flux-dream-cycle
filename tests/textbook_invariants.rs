//! Invariants stated in the README.
use flux_dream_cycle::scheduler::Scheduler;
use flux_dream_cycle::task::*;
use flux_dream_cycle::{CircadianRhythm, DreamState};

#[test]
fn priority_order_and_ties() {
    let mut s = Scheduler::new();
    s.add("low", LOW, 0, false, 0);
    let a = s.add("crit-a", CRITICAL, 0, false, 0);
    s.add("crit-b", CRITICAL, 0, false, 0);
    assert_eq!(s.next().unwrap().id, a); // tie -> earliest
}

#[test]
fn retry_budget_is_four_runs() {
    let mut s = Scheduler::new();
    let id = s.add("flaky", NORMAL, 0, false, 0);
    for _ in 0..3 {
        s.start(id).unwrap();
        s.fail(id).unwrap();
        assert_eq!(s.find(id).unwrap().state, PENDING);
    }
    s.start(id).unwrap();
    s.fail(id).unwrap();
    assert_eq!(s.find(id).unwrap().state, FAILED);
}

#[test]
fn overdue_boundary_and_deadline_zero() {
    let mut s = Scheduler::new();
    s.add("none", NORMAL, 0, false, 0);
    s.add("due", NORMAL, 50, false, 0);
    assert_eq!(s.overdue(50).len(), 0); // now > deadline required
    assert_eq!(s.overdue(51).len(), 1);
}

#[test]
fn illegal_transitions_are_errors_not_panics() {
    let mut s = Scheduler::new();
    let id = s.add("t", NORMAL, 0, false, 0);
    assert!(s.complete(id).is_err());
    assert!(s.start(999).is_err());
    s.start(id).unwrap();
    assert!(s.start(id).is_err());
}

#[test]
fn circadian_night_is_deep_sleep() {
    assert_eq!(
        CircadianRhythm::standard().target_state_at(2.0),
        DreamState::DeepSleep
    );
}
