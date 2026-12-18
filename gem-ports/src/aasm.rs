//! A focused port of the AASM state machine gem.
//!
//! Supports named events, multiple source states, optional guards, history
//! entries and allowed-event queries. Callbacks and ActiveRecord persistence
//! are not part of this port.

use std::fmt;

type Guard<S> = Box<dyn Fn(&S) -> bool>;

struct Transition<S> {
    event: String,
    from: Vec<S>,
    to: S,
    guard: Option<Guard<S>>,
}

/// One completed transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry<S> {
    pub event: String,
    pub from: S,
    pub to: S,
}

/// Why an event could not be fired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AasmError<S> {
    InvalidTransition { from: S, event: String },
    GuardFailed { from: S, event: String },
}

impl<S: fmt::Debug> fmt::Display for AasmError<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AasmError::InvalidTransition { from, event } => {
                write!(f, "event {event:?} is not valid from state {from:?}")
            }
            AasmError::GuardFailed { from, event } => {
                write!(f, "guard failed for event {event:?} in state {from:?}")
            }
        }
    }
}

impl<S: fmt::Debug> std::error::Error for AasmError<S> {}

/// A deterministic finite state machine built from event rules.
pub struct StateMachine<S: Clone + PartialEq> {
    state: S,
    transitions: Vec<Transition<S>>,
    history: Vec<HistoryEntry<S>>,
}

impl<S: Clone + PartialEq + fmt::Debug> StateMachine<S> {
    pub fn new(initial: S) -> Self {
        Self {
            state: initial,
            transitions: Vec::new(),
            history: Vec::new(),
        }
    }

    /// Add a transition that fires for any state in `from`.
    pub fn with_transition(mut self, event: &str, from: &[S], to: S) -> Self {
        self.transitions.push(Transition {
            event: event.to_string(),
            from: from.to_vec(),
            to,
            guard: None,
        });
        self
    }

    /// Add a transition with a guard. The guard sees the source state.
    pub fn with_guarded_transition(
        mut self,
        event: &str,
        from: &[S],
        to: S,
        guard: impl Fn(&S) -> bool + 'static,
    ) -> Self {
        self.transitions.push(Transition {
            event: event.to_string(),
            from: from.to_vec(),
            to,
            guard: Some(Box::new(guard)),
        });
        self
    }

    pub fn state(&self) -> &S {
        &self.state
    }

    pub fn history(&self) -> &[HistoryEntry<S>] {
        &self.history
    }

    /// Return true when an event has a rule from the current state and its
    /// guard passes.
    pub fn can_fire(&self, event: &str) -> bool {
        self.transitions.iter().any(|rule| {
            rule.event == event
                && rule.from.contains(&self.state)
                && rule.guard.as_ref().map(|g| g(&self.state)).unwrap_or(true)
        })
    }

    /// List events that can fire from the current state, in rule order.
    pub fn allowed_events(&self) -> Vec<String> {
        let mut events = Vec::new();
        for rule in &self.transitions {
            if !rule.from.contains(&self.state) || events.contains(&rule.event) {
                continue;
            }
            if rule.guard.as_ref().map(|g| g(&self.state)).unwrap_or(true) {
                events.push(rule.event.clone());
            }
        }
        events
    }

    /// Fire an event and return the new state. A failed fire leaves the state
    /// and history unchanged.
    pub fn fire(&mut self, event: &str) -> Result<&S, AasmError<S>> {
        let Some(index) = self
            .transitions
            .iter()
            .position(|rule| rule.event == event && rule.from.contains(&self.state))
        else {
            return Err(AasmError::InvalidTransition {
                from: self.state.clone(),
                event: event.to_string(),
            });
        };
        {
            let rule = &self.transitions[index];
            if let Some(guard) = &rule.guard {
                if !guard(&self.state) {
                    return Err(AasmError::GuardFailed {
                        from: self.state.clone(),
                        event: event.to_string(),
                    });
                }
            }
        }
        let from = self.state.clone();
        let to = self.transitions[index].to.clone();
        self.state = to.clone();
        self.history.push(HistoryEntry {
            event: event.to_string(),
            from,
            to,
        });
        Ok(&self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order_machine() -> StateMachine<&'static str> {
        StateMachine::new("pending")
            .with_transition("pay", &["pending"], "paid")
            .with_transition("ship", &["paid"], "shipped")
            .with_transition("cancel", &["pending", "paid"], "canceled")
            .with_transition("reopen", &["canceled"], "pending")
    }

    #[test]
    fn fires_events_in_order_and_records_history() {
        let mut machine = order_machine();
        assert!(machine.can_fire("pay"));
        assert!(!machine.can_fire("ship"));
        assert_eq!(machine.fire("pay").unwrap(), &"paid");
        assert_eq!(machine.fire("ship").unwrap(), &"shipped");

        assert_eq!(machine.history().len(), 2);
        assert_eq!(machine.history()[0].from, "pending");
        assert_eq!(machine.history()[1].to, "shipped");
        assert!(!machine.can_fire("pay"));
        assert!(machine.fire("pay").is_err());
    }

    #[test]
    fn rejects_invalid_events_without_changing_state() {
        let mut machine = order_machine();
        let error = machine.fire("ship").unwrap_err();
        assert_eq!(
            error,
            AasmError::InvalidTransition {
                from: "pending",
                event: "ship".into(),
            }
        );
        assert_eq!(machine.state(), &"pending");
        assert!(machine.history().is_empty());
    }

    #[test]
    fn guards_block_transitions_until_they_pass() {
        let mut machine = StateMachine::new(("draft", false))
            .with_guarded_transition(
                "publish",
                &[("draft", false), ("draft", true)],
                ("published", true),
                |state| state.1,
            )
            .with_transition("archive", &[("published", true)], ("archived", true));

        assert!(!machine.can_fire("publish"));
        assert_eq!(
            machine.fire("publish").unwrap_err(),
            AasmError::GuardFailed {
                from: ("draft", false),
                event: "publish".into(),
            }
        );
        assert_eq!(machine.state(), &("draft", false));

        let mut ready = StateMachine::new(("draft", true)).with_guarded_transition(
            "publish",
            &[("draft", true)],
            ("published", true),
            |s| s.1,
        );
        assert_eq!(ready.fire("publish").unwrap(), &("published", true));
    }

    #[test]
    fn lists_available_events_for_current_state() {
        let machine = order_machine();
        assert_eq!(machine.allowed_events(), vec!["pay", "cancel"]);

        let mut paid = order_machine();
        paid.fire("pay").unwrap();
        assert_eq!(paid.allowed_events(), vec!["ship", "cancel"]);

        let mut canceled = order_machine();
        canceled.fire("cancel").unwrap();
        assert_eq!(canceled.allowed_events(), vec!["reopen"]);
    }
}
