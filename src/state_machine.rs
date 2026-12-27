//! Dream state machine with five distinct consciousness states.
use std::fmt;

/// The possible states of the dreaming consciousness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DreamState {
    /// Not sleeping (depth 0).
    Awake,
    /// Light sleep (depth 1).
    LightSleep,
    /// Deep sleep (depth 3, the deepest).
    DeepSleep,
    /// REM sleep, dreaming (depth 2).
    Rem,
    /// Lucid dreaming (depth 2).
    Lucid,
}

impl fmt::Display for DreamState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DreamState::Awake => write!(f, "AWAKE"),
            DreamState::LightSleep => write!(f, "LIGHT_SLEEP"),
            DreamState::DeepSleep => write!(f, "DEEP_SLEEP"),
            DreamState::Rem => write!(f, "REM"),
            DreamState::Lucid => write!(f, "LUCID"),
        }
    }
}

impl DreamState {
    /// Returns true if this state is any form of sleep.
    pub fn is_sleeping(&self) -> bool {
        matches!(
            self,
            DreamState::LightSleep | DreamState::DeepSleep | DreamState::Rem | DreamState::Lucid
        )
    }

    /// Returns true if the state involves dreaming.
    pub fn is_dreaming(&self) -> bool {
        matches!(self, DreamState::Rem | DreamState::Lucid)
    }

    /// Depth of sleep: Awake 0, LightSleep 1, Rem 2, Lucid 2, DeepSleep 3
    /// (the maximum is 3, not 4 as an earlier comment said).
    pub fn depth(&self) -> u8 {
        match self {
            DreamState::Awake => 0,
            DreamState::LightSleep => 1,
            DreamState::DeepSleep => 3,
            DreamState::Rem => 2,
            DreamState::Lucid => 2,
        }
    }

    /// Returns all valid transitions from this state.
    pub fn valid_transitions(&self) -> Vec<DreamState> {
        match self {
            DreamState::Awake => vec![DreamState::LightSleep],
            DreamState::LightSleep => {
                vec![DreamState::Awake, DreamState::DeepSleep, DreamState::Rem]
            }
            DreamState::DeepSleep => vec![DreamState::LightSleep, DreamState::Rem],
            DreamState::Rem => vec![DreamState::LightSleep, DreamState::Awake, DreamState::Lucid],
            DreamState::Lucid => vec![DreamState::Rem, DreamState::Awake, DreamState::LightSleep],
        }
    }

    /// Check if transitioning to target state is valid: a listed
    /// transition, or the same state (a no-op, always allowed).
    pub fn can_transition_to(&self, target: &DreamState) -> bool {
        if self == target {
            return true; // self-transitions are allowed (no-op)
        }
        self.valid_transitions().contains(target)
    }
}

/// A record of a state transition event.
#[derive(Clone, Debug)]
pub struct TransitionEvent {
    /// State before.
    pub from: DreamState,
    /// State after.
    pub to: DreamState,
    /// Machine tick at which it happened.
    pub tick: u64,
}

/// The dream state machine that manages consciousness transitions.
pub struct DreamStateMachine {
    /// Current state (starts `Awake`).
    pub state: DreamState,
    /// Tick counter, advanced only by [`advance`](Self::advance).
    pub tick: u64,
    /// Every successful transition, in order (self-transitions included).
    pub history: Vec<TransitionEvent>,
}

impl Default for DreamStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl DreamStateMachine {
    /// Awake at tick 0 with empty history.
    pub fn new() -> Self {
        Self {
            state: DreamState::Awake,
            tick: 0,
            history: Vec::new(),
        }
    }

    /// Advance time by one tick.
    pub fn advance(&mut self) {
        self.tick += 1;
    }

    /// Attempt to transition to a new dream state.
    ///
    /// # Errors
    /// `"Cannot transition from X to Y"` if `target` is not in
    /// `state.valid_transitions()` and differs from `state`; the state is
    /// then unchanged.
    pub fn transition(&mut self, target: DreamState) -> Result<(), String> {
        if self.state.can_transition_to(&target) {
            let from = self.state;
            self.history.push(TransitionEvent {
                from,
                to: target,
                tick: self.tick,
            });
            self.state = target;
            Ok(())
        } else {
            Err(format!(
                "Cannot transition from {} to {}",
                self.state, target
            ))
        }
    }

    /// Get the total number of transitions that occurred.
    pub fn transition_count(&self) -> usize {
        self.history.len()
    }

    /// Ticks spent in `state` from tick 0 to the current tick, assuming the
    /// machine started `Awake` (true unless `state`/`history` were edited
    /// directly).
    pub fn ticks_in_state(&self, state: DreamState) -> u64 {
        let mut count = 0u64;
        let mut current = DreamState::Awake;
        let mut last_change_tick = 0u64;

        for event in &self.history {
            if current == state {
                count += event.tick - last_change_tick;
            }
            current = event.to;
            last_change_tick = event.tick;
        }
        // Account for time spent in current state after last transition
        if current == state {
            count += self.tick - last_change_tick;
        }
        count
    }

    /// Return a reference to the transition history.
    pub fn history(&self) -> &[TransitionEvent] {
        &self.history
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dream_state_display() {
        assert_eq!(DreamState::Awake.to_string(), "AWAKE");
        assert_eq!(DreamState::Lucid.to_string(), "LUCID");
    }

    #[test]
    fn test_is_sleeping() {
        assert!(!DreamState::Awake.is_sleeping());
        assert!(DreamState::LightSleep.is_sleeping());
        assert!(DreamState::DeepSleep.is_sleeping());
        assert!(DreamState::Rem.is_sleeping());
        assert!(DreamState::Lucid.is_sleeping());
    }

    #[test]
    fn test_is_dreaming() {
        assert!(!DreamState::Awake.is_dreaming());
        assert!(!DreamState::LightSleep.is_dreaming());
        assert!(!DreamState::DeepSleep.is_dreaming());
        assert!(DreamState::Rem.is_dreaming());
        assert!(DreamState::Lucid.is_dreaming());
    }

    #[test]
    fn test_depth_ordering() {
        assert!(DreamState::Awake.depth() < DreamState::LightSleep.depth());
        assert!(DreamState::DeepSleep.depth() > DreamState::Rem.depth());
    }

    #[test]
    fn test_valid_transitions() {
        let awake_transitions = DreamState::Awake.valid_transitions();
        assert!(awake_transitions.contains(&DreamState::LightSleep));
        assert!(!awake_transitions.contains(&DreamState::DeepSleep));
    }

    #[test]
    fn test_state_machine_new() {
        let sm = DreamStateMachine::new();
        assert_eq!(sm.state, DreamState::Awake);
        assert_eq!(sm.tick, 0);
        assert!(sm.history.is_empty());
    }

    #[test]
    fn test_valid_transition() {
        let mut sm = DreamStateMachine::new();
        assert!(sm.transition(DreamState::LightSleep).is_ok());
        assert_eq!(sm.state, DreamState::LightSleep);
        assert_eq!(sm.transition_count(), 1);
    }

    #[test]
    fn test_invalid_transition() {
        let mut sm = DreamStateMachine::new();
        assert!(sm.transition(DreamState::DeepSleep).is_err());
        assert_eq!(sm.state, DreamState::Awake);
    }

    #[test]
    fn test_full_sleep_cycle() {
        let mut sm = DreamStateMachine::new();
        sm.advance();
        sm.transition(DreamState::LightSleep).unwrap();
        sm.advance();
        sm.transition(DreamState::DeepSleep).unwrap();
        sm.advance();
        sm.transition(DreamState::Rem).unwrap();
        sm.advance();
        sm.transition(DreamState::Lucid).unwrap();
        sm.advance();
        sm.transition(DreamState::Awake).unwrap();
        assert_eq!(sm.transition_count(), 5);
        assert_eq!(sm.state, DreamState::Awake);
    }

    #[test]
    fn test_ticks_in_state() {
        let mut sm = DreamStateMachine::new();
        sm.advance(); // tick 1
        sm.advance(); // tick 2
        sm.advance(); // tick 3
        sm.transition(DreamState::LightSleep).unwrap(); // at tick 3
        sm.advance(); // tick 4
        sm.advance(); // tick 5
                      // Awake from 0..3 = 3 ticks
        assert_eq!(sm.ticks_in_state(DreamState::Awake), 3);
    }
}
