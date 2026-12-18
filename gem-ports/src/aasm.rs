//! A clean-room port of the AASM state machine gem.
//!
//! [`StateMachine`] is a small, allocation-light runtime without callbacks.
//! [`Fsm`] and [`MachineBuilder`] provide the broader AASM behaviour: states,
//! events, multiple transitions with guards and `unless` guards, targeted and
//! argument-carrying events, ordered callbacks for event, state, transition
//! and global phases, error and ensure handling, history, inspection helpers,
//! configuration (whiny mode, namespaces, timestamps) and a [`Persistence`]
//! adapter trait. ActiveRecord/ORM models stay outside this pure Rust core.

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
    ///
    /// When several rules exist for the same event and source state, a rule
    /// whose guard passes is selected. Rules whose guards fail are skipped.
    pub fn fire(&mut self, event: &str) -> Result<&S, AasmError<S>> {
        let mut matched_state = false;
        let mut chosen = None;
        for (index, rule) in self.transitions.iter().enumerate() {
            if rule.event != event || !rule.from.contains(&self.state) {
                continue;
            }
            matched_state = true;
            if rule.guard.as_ref().map(|g| g(&self.state)).unwrap_or(true) {
                chosen = Some(index);
                break;
            }
        }
        let Some(index) = chosen else {
            return if matched_state {
                Err(AasmError::GuardFailed {
                    from: self.state.clone(),
                    event: event.to_string(),
                })
            } else {
                Err(AasmError::InvalidTransition {
                    from: self.state.clone(),
                    event: event.to_string(),
                })
            };
        };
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

// ---------------------------------------------------------------------------
// Full-featured machine with callbacks, guards, payloads and persistence
// ---------------------------------------------------------------------------

/// A callback argument passed to guards and callbacks.
///
/// AASM accepts arbitrary Ruby values as event arguments. This port carries
/// the common data shapes in one small enum so callbacks stay strongly typed.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Symbol(String),
}

impl Arg {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Arg::Str(value) | Arg::Symbol(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Arg::Null)
    }
}

impl From<&str> for Arg {
    fn from(value: &str) -> Self {
        Arg::Str(value.to_string())
    }
}

impl From<String> for Arg {
    fn from(value: String) -> Self {
        Arg::Str(value)
    }
}

impl From<bool> for Arg {
    fn from(value: bool) -> Self {
        Arg::Bool(value)
    }
}

impl From<i64> for Arg {
    fn from(value: i64) -> Self {
        Arg::Int(value)
    }
}

impl From<f64> for Arg {
    fn from(value: f64) -> Self {
        Arg::Float(value)
    }
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arg::Null => Ok(()),
            Arg::Bool(value) => write!(f, "{value}"),
            Arg::Int(value) => write!(f, "{value}"),
            Arg::Float(value) => write!(f, "{value}"),
            Arg::Str(value) | Arg::Symbol(value) => write!(f, "{value}"),
        }
    }
}

/// The point in an event's life cycle at which a callback runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CallbackPhase {
    BeforeAllEvents,
    Before,
    Guard,
    UnlessGuard,
    BeforeExit,
    Exit,
    AfterAllTransitions,
    After,
    BeforeEnter,
    Enter,
    BeforeSuccess,
    Success,
    AfterExit,
    AfterEnter,
    AfterAllEvents,
    Error,
    ErrorOnAllEvents,
    Ensure,
    EnsureOnAllEvents,
    BeforeTransaction,
    BeforeAllTransactions,
    AfterCommit,
    AfterAllCommits,
    AfterTransaction,
    AfterAllTransactions,
}

/// A callback can stop the remaining callbacks in its list with [`Halt`], or
/// fail the event with a message.
///
/// [`Halt`]: CallbackError::Halt
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallbackError {
    /// Stop the rest of this callback list, like `throw :halt_aasm_chain`.
    Halt,
    /// Fail the event with an error message, like a raised exception.
    Message(String),
}

impl CallbackError {
    pub fn message(message: impl Into<String>) -> Self {
        CallbackError::Message(message.into())
    }
}

impl fmt::Display for CallbackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallbackError::Halt => write!(f, "callback chain halted"),
            CallbackError::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CallbackError {}

/// Event metadata given to every guard and callback.
#[derive(Debug)]
pub struct EventContext<'a, S> {
    pub event: &'a str,
    /// Event name including `!` for a persisted (bang) fire.
    pub current_event: &'a str,
    pub from: &'a S,
    pub to: &'a S,
    pub args: &'a [Arg],
    pub phase: CallbackPhase,
    pub persisted: bool,
    pub error: Option<&'a str>,
}

impl<S> EventContext<'_, S> {
    pub fn error_message(&self) -> Option<&str> {
        self.error
    }
}

type CallbackFn<S, C> = Box<
    dyn for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
        + 'static,
>;
type GuardFn<S, C> = Box<dyn for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static>;

struct CallbackEntry<S, C> {
    phase: CallbackPhase,
    func: CallbackFn<S, C>,
}

struct Callbacks<S, C> {
    entries: Vec<CallbackEntry<S, C>>,
}

impl<S, C> Default for Callbacks<S, C> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<S, C> Callbacks<S, C> {
    fn push<F>(&mut self, phase: CallbackPhase, func: F)
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.entries.push(CallbackEntry {
            phase,
            func: Box::new(func),
        });
    }

    fn has(&self, phase: CallbackPhase) -> bool {
        self.entries.iter().any(|entry| entry.phase == phase)
    }

    fn run(
        &mut self,
        phase: CallbackPhase,
        record: &mut C,
        event: &EventContext<S>,
    ) -> Result<(), CallbackError> {
        for entry in self.entries.iter_mut() {
            if entry.phase != phase {
                continue;
            }
            match (entry.func)(record, event) {
                Ok(()) => {}
                Err(CallbackError::Halt) => break,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn run_error(
        &mut self,
        phase: CallbackPhase,
        record: &mut C,
        event: &EventContext<S>,
    ) -> Result<bool, CallbackError> {
        let mut handled = false;
        for entry in self.entries.iter_mut() {
            if entry.phase != phase {
                continue;
            }
            match (entry.func)(record, event) {
                Ok(()) => handled = true,
                Err(CallbackError::Halt) => break,
                Err(error) => return Err(error),
            }
        }
        Ok(handled)
    }
}

struct GuardDef<S, C> {
    label: String,
    func: GuardFn<S, C>,
}

/// Behavior switches matching the AASM state-machine configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineConfig {
    pub column: String,
    pub whiny_transitions: bool,
    pub create_scopes: bool,
    pub whiny_persistence: bool,
    pub skip_validation_on_save: bool,
    pub use_transactions: bool,
    pub requires_new_transaction: bool,
    pub requires_lock: bool,
    pub timestamps: bool,
    pub no_direct_assignment: bool,
    pub namespace: Namespace,
    pub enum_name: Option<String>,
    pub machine_name: String,
    pub hide_warnings: bool,
}

impl Default for MachineConfig {
    fn default() -> Self {
        Self {
            column: "aasm_state".to_string(),
            whiny_transitions: true,
            create_scopes: true,
            whiny_persistence: true,
            skip_validation_on_save: false,
            use_transactions: true,
            requires_new_transaction: true,
            requires_lock: false,
            timestamps: false,
            no_direct_assignment: false,
            namespace: Namespace::Disabled,
            enum_name: None,
            machine_name: "default".to_string(),
            hide_warnings: false,
        }
    }
}

/// How reader methods and constants are namespaced in AASM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Namespace {
    Disabled,
    MachineName,
    Named(String),
}

impl Namespace {
    fn suffix(&self, machine_name: &str) -> Option<String> {
        match self {
            Namespace::Disabled => None,
            Namespace::MachineName => Some(machine_name.to_string()),
            Namespace::Named(name) => Some(name.clone()),
        }
    }
}

/// An adapter that loads and saves the current state for a machine.
pub trait Persistence<C, S> {
    /// Load a saved state, or `None` when no saved state exists.
    fn load(&mut self, context: &mut C) -> Option<S>;

    /// Save a transition. `Ok(false)` means the save was rejected and the
    /// transition must be rolled back; `Err` aborts the event with an error.
    fn save(
        &mut self,
        context: &mut C,
        transition: &PersistenceContext<'_, S>,
    ) -> Result<bool, String>;
}

/// The transition passed to [`Persistence::save`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceContext<'a, S> {
    pub event: &'a str,
    pub from: &'a S,
    pub to: &'a S,
}

fn callback_message(error: CallbackError) -> String {
    match error {
        CallbackError::Halt => "callback chain halted".to_string(),
        CallbackError::Message(message) => message,
    }
}

fn ruby_capitalize(input: &str) -> String {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = first.to_uppercase().collect::<String>();
    out.extend(chars.flat_map(char::to_lowercase));
    out
}

fn humanize(name: &str) -> String {
    ruby_capitalize(&name.replace('_', " "))
}

/// One defined state and its callbacks.
pub struct StateDef<S, C> {
    pub name: S,
    pub display_name: String,
    callbacks: Callbacks<S, C>,
}

impl<S, C> StateDef<S, C> {
    pub fn name(&self) -> &S {
        &self.name
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn has_callback(&self, phase: CallbackPhase) -> bool {
        self.callbacks.has(phase)
    }

    /// Return the value used in a state select list: display name, state name.
    pub fn for_select(&self) -> (String, String)
    where
        S: fmt::Display,
    {
        (self.display_name.clone(), self.name.to_string())
    }
}

impl<S: fmt::Display, C> fmt::Display for StateDef<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl<S: fmt::Debug, C> fmt::Debug for StateDef<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StateDef")
            .field("name", &self.name)
            .field("display_name", &self.display_name)
            .finish_non_exhaustive()
    }
}

impl<S: PartialEq, C> PartialEq for StateDef<S, C> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<S: PartialEq, C> PartialEq<S> for StateDef<S, C> {
    fn eq(&self, other: &S) -> bool {
        &self.name == other
    }
}

/// Builder for one state.
pub struct StateBuilder<S, C> {
    name: S,
    display: Option<String>,
    initial: Option<bool>,
    callbacks: Callbacks<S, C>,
}

impl<S: fmt::Display, C> StateBuilder<S, C> {
    fn new(name: S) -> Self {
        let display = Some(humanize(&name.to_string()));
        Self {
            name,
            display,
            initial: None,
            callbacks: Callbacks::default(),
        }
    }

    /// Mark this state as initial (or explicitly not initial).
    pub fn initial(mut self, initial: bool) -> Self {
        self.initial = Some(initial);
        self
    }

    /// Override the human display name of the state.
    pub fn display(mut self, display: impl Into<String>) -> Self {
        self.display = Some(display.into());
        self
    }

    /// Add a callback for an arbitrary state phase.
    pub fn callback<F>(mut self, phase: CallbackPhase, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callbacks.push(phase, func);
        self
    }

    pub fn before_enter<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::BeforeEnter, func)
    }

    pub fn enter<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Enter, func)
    }

    pub fn after_enter<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::AfterEnter, func)
    }

    pub fn before_exit<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::BeforeExit, func)
    }

    pub fn exit<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Exit, func)
    }

    pub fn after_exit<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::AfterExit, func)
    }
}

/// One transition rule: zero or more source states and one or more targets.
///
/// An empty source list matches every state, like AASM's transition without
/// `:from`. Multiple targets are tried in order; the first is the default.
pub struct TransitionDef<S, C> {
    from_states: Vec<S>,
    targets: Vec<S>,
    callbacks: Callbacks<S, C>,
    guards: Vec<GuardDef<S, C>>,
    unless_guards: Vec<GuardDef<S, C>>,
}

impl<S, C> TransitionDef<S, C> {
    pub fn from_states(&self) -> &[S] {
        &self.from_states
    }

    /// The single source state, or `None` for a transition from any state.
    pub fn from(&self) -> Option<&S> {
        self.from_states.first()
    }

    pub fn targets(&self) -> &[S] {
        &self.targets
    }

    /// Default target state.
    pub fn to(&self) -> &S {
        &self.targets[0]
    }

    pub fn matches_from(&self, state: &S) -> bool
    where
        S: PartialEq,
    {
        self.from_states.is_empty() || self.from_states.iter().any(|from| from == state)
    }

    pub fn matches_target(&self, state: &S) -> bool
    where
        S: PartialEq,
    {
        self.targets.iter().any(|target| target == state)
    }

    pub fn has_guard(&self) -> bool {
        !self.guards.is_empty() || !self.unless_guards.is_empty()
    }

    pub fn has_callback(&self, phase: CallbackPhase) -> bool {
        self.callbacks.has(phase)
    }
}

impl<S: PartialEq, C> PartialEq for TransitionDef<S, C> {
    fn eq(&self, other: &Self) -> bool {
        self.from_states == other.from_states && self.targets == other.targets
    }
}

impl<S: fmt::Debug, C> fmt::Debug for TransitionDef<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransitionDef")
            .field("from_states", &self.from_states)
            .field("targets", &self.targets)
            .finish_non_exhaustive()
    }
}

/// Builder for one transition rule.
pub struct TransitionBuilder<S, C> {
    from_states: Vec<S>,
    targets: Vec<S>,
    callbacks: Callbacks<S, C>,
    guards: Vec<GuardDef<S, C>>,
    unless_guards: Vec<GuardDef<S, C>>,
}

impl<S, C> TransitionBuilder<S, C> {
    fn new(from_states: Vec<S>, targets: Vec<S>) -> Self {
        Self {
            from_states,
            targets,
            callbacks: Callbacks::default(),
            guards: Vec::new(),
            unless_guards: Vec::new(),
        }
    }

    /// Run a callback after the transition is selected but before state entry.
    pub fn after<F>(mut self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callbacks.push(CallbackPhase::After, func);
        self
    }

    /// Deprecated AASM alias for [`after`](Self::after).
    pub fn on_transition<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.after(func)
    }

    /// Run a callback after a persisted transition succeeds.
    pub fn success<F>(mut self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callbacks.push(CallbackPhase::Success, func);
        self
    }

    /// Add a callback for an arbitrary transition phase.
    pub fn callback<F>(mut self, phase: CallbackPhase, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callbacks.push(phase, func);
        self
    }

    /// Add a guard. It must return true for this transition to be allowed.
    pub fn guard<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.guard_named("guard", func)
    }

    /// Add a guard with a failure label reported in `InvalidTransition`.
    pub fn guard_named<F>(mut self, label: impl Into<String>, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.guards.push(GuardDef {
            label: label.into(),
            func: Box::new(func),
        });
        self
    }

    /// Add an inverted guard: it must return false for the transition to pass.
    pub fn unless<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.unless_named("unless", func)
    }

    pub fn unless_named<F>(mut self, label: impl Into<String>, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.unless_guards.push(GuardDef {
            label: label.into(),
            func: Box::new(func),
        });
        self
    }

    fn finish(self) -> TransitionDef<S, C> {
        TransitionDef {
            from_states: self.from_states,
            targets: self.targets,
            callbacks: self.callbacks,
            guards: self.guards,
            unless_guards: self.unless_guards,
        }
    }
}

/// One defined event, its callbacks, guards and transition rules.
pub struct EventDef<S, C> {
    pub name: String,
    pub display_name: String,
    callbacks: Callbacks<S, C>,
    guards: Vec<GuardDef<S, C>>,
    unless_guards: Vec<GuardDef<S, C>>,
    transitions: Vec<TransitionDef<S, C>>,
}

impl<S, C> EventDef<S, C> {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn transitions(&self) -> &[TransitionDef<S, C>] {
        &self.transitions
    }

    pub fn transitions_from_state(&self, state: &S) -> Vec<&TransitionDef<S, C>>
    where
        S: PartialEq,
    {
        self.transitions
            .iter()
            .filter(|transition| transition.matches_from(state))
            .collect()
    }

    pub fn transitions_from_state_mut(&mut self, state: &S) -> Vec<&mut TransitionDef<S, C>>
    where
        S: PartialEq,
    {
        self.transitions
            .iter_mut()
            .filter(|transition| transition.matches_from(state))
            .collect()
    }

    pub fn has_transitions_from_state(&self, state: &S) -> bool
    where
        S: PartialEq,
    {
        self.transitions
            .iter()
            .any(|transition| transition.matches_from(state))
    }

    pub fn transitions_to_state(&self, state: &S) -> Vec<&TransitionDef<S, C>>
    where
        S: PartialEq,
    {
        self.transitions
            .iter()
            .filter(|transition| transition.matches_target(state))
            .collect()
    }

    pub fn has_transitions_to_state(&self, state: &S) -> bool
    where
        S: PartialEq,
    {
        self.transitions
            .iter()
            .any(|transition| transition.matches_target(state))
    }

    pub fn has_event_guard(&self) -> bool {
        !self.guards.is_empty() || !self.unless_guards.is_empty()
    }

    pub fn has_callback(&self, phase: CallbackPhase) -> bool {
        self.callbacks.has(phase)
    }
}

impl<S, C> fmt::Display for EventDef<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl<S, C> fmt::Debug for EventDef<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventDef")
            .field("name", &self.name)
            .field("display_name", &self.display_name)
            .field("transitions", &self.transitions.len())
            .finish_non_exhaustive()
    }
}

impl<S, C> PartialEq for EventDef<S, C> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<S, C> PartialEq<str> for EventDef<S, C> {
    fn eq(&self, other: &str) -> bool {
        self.name == other
    }
}

/// Builder for one event.
pub struct EventBuilder<S, C> {
    name: String,
    display: Option<String>,
    callbacks: Callbacks<S, C>,
    guards: Vec<GuardDef<S, C>>,
    unless_guards: Vec<GuardDef<S, C>>,
    transitions: Vec<TransitionDef<S, C>>,
}

impl<S, C> EventBuilder<S, C> {
    fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let display = humanize(&name);
        Self {
            name,
            display: Some(display),
            callbacks: Callbacks::default(),
            guards: Vec::new(),
            unless_guards: Vec::new(),
            transitions: Vec::new(),
        }
    }

    pub fn display(mut self, display: impl Into<String>) -> Self {
        self.display = Some(display.into());
        self
    }

    pub fn callback<F>(mut self, phase: CallbackPhase, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callbacks.push(phase, func);
        self
    }

    pub fn before<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Before, func)
    }

    pub fn after<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::After, func)
    }

    pub fn before_success<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::BeforeSuccess, func)
    }

    pub fn success<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Success, func)
    }

    pub fn error<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Error, func)
    }

    pub fn ensure<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::Ensure, func)
    }

    pub fn after_commit<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::AfterCommit, func)
    }

    pub fn before_transaction<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::BeforeTransaction, func)
    }

    pub fn after_transaction<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.callback(CallbackPhase::AfterTransaction, func)
    }

    pub fn guard<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.guard_named("guard", func)
    }

    pub fn guard_named<F>(mut self, label: impl Into<String>, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.guards.push(GuardDef {
            label: label.into(),
            func: Box::new(func),
        });
        self
    }

    pub fn unless<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.unless_named("unless", func)
    }

    pub fn unless_named<F>(mut self, label: impl Into<String>, func: F) -> Self
    where
        F: for<'a, 'b, 'c> Fn(&'a C, &'b EventContext<'c, S>) -> bool + 'static,
    {
        self.unless_guards.push(GuardDef {
            label: label.into(),
            func: Box::new(func),
        });
        self
    }

    /// Add a single-source, single-target transition.
    pub fn transition(mut self, from: S, to: S) -> Self {
        self.transitions
            .push(TransitionBuilder::new(vec![from], vec![to]).finish());
        self
    }

    /// Add a transition from any state to `targets`.
    pub fn transition_to(mut self, targets: impl IntoIterator<Item = S>) -> Self {
        let targets: Vec<S> = targets.into_iter().collect();
        if !targets.is_empty() {
            self.transitions
                .push(TransitionBuilder::new(Vec::new(), targets).finish());
        }
        self
    }

    /// Add a transition from every source in `from` to every target in `to`.
    pub fn transition_from(
        self,
        from: impl IntoIterator<Item = S>,
        to: impl IntoIterator<Item = S>,
    ) -> Self {
        self.transition_with(from, to, |transition| transition)
    }

    /// Add a transition and configure its guards and callbacks.
    ///
    /// An empty `from` list matches every state, like AASM's transition with
    /// no `:from` option.
    pub fn transition_with<F>(
        mut self,
        from: impl IntoIterator<Item = S>,
        to: impl IntoIterator<Item = S>,
        configure: F,
    ) -> Self
    where
        F: FnOnce(TransitionBuilder<S, C>) -> TransitionBuilder<S, C>,
    {
        let from: Vec<S> = from.into_iter().collect();
        let targets: Vec<S> = to.into_iter().collect();
        if targets.is_empty() {
            return self;
        }
        let builder = configure(TransitionBuilder::new(from, targets));
        self.transitions.push(builder.finish());
        self
    }

    fn finish(self) -> EventDef<S, C> {
        EventDef {
            name: self.name,
            display_name: self.display.unwrap_or_default(),
            callbacks: self.callbacks,
            guards: self.guards,
            unless_guards: self.unless_guards,
            transitions: self.transitions,
        }
    }
}

type TimestampCallback<S, C> = Box<dyn for<'a, 'b> FnMut(&'a mut C, &'b S) + 'static>;
type InitialStateFn<S, C> = Box<dyn for<'a> Fn(&'a C) -> S + 'static>;
type EventFiredHook<C, S> =
    Box<dyn for<'a, 'b, 'c, 'd> FnMut(&'a mut C, &'b str, &'c S, &'d S) + 'static>;
type EventFailedHook<C, S> = Box<dyn for<'a, 'b, 'c> FnMut(&'a mut C, &'b str, &'c S) + 'static>;

/// The complete definition of a state machine, built by [`MachineBuilder`].
pub struct MachineDefinition<S, C> {
    states: Vec<StateDef<S, C>>,
    events: Vec<EventDef<S, C>>,
    initial_state: Option<S>,
    initial_state_fn: Option<InitialStateFn<S, C>>,
    pub config: MachineConfig,
    global_callbacks: Callbacks<S, C>,
    timestamp_callback: Option<TimestampCallback<S, C>>,
    event_fired_hook: Option<EventFiredHook<C, S>>,
    event_failed_hook: Option<EventFailedHook<C, S>>,
}

impl<S, C> MachineDefinition<S, C> {
    /// Whether the initial state is chosen by a context-dependent callback.
    pub fn has_dynamic_initial_state(&self) -> bool {
        self.initial_state_fn.is_some()
    }

    fn resolve_initial(&self, context: &C) -> Option<S>
    where
        S: Clone,
    {
        if let Some(resolver) = &self.initial_state_fn {
            return Some(resolver(context));
        }
        self.initial_state
            .clone()
            .or_else(|| self.states.first().map(|state| state.name.clone()))
    }
    pub fn states(&self) -> &[StateDef<S, C>] {
        &self.states
    }

    pub fn events(&self) -> &[EventDef<S, C>] {
        &self.events
    }

    pub fn initial_state(&self) -> Option<&S> {
        self.initial_state.as_ref()
    }

    pub fn state(&self, name: &S) -> Option<&StateDef<S, C>>
    where
        S: PartialEq,
    {
        self.states.iter().find(|state| &state.name == name)
    }

    pub fn event(&self, name: &str) -> Option<&EventDef<S, C>> {
        self.events.iter().find(|event| event.name == name)
    }

    pub fn state_names(&self) -> Vec<&S> {
        self.states.iter().map(|state| &state.name).collect()
    }

    pub fn event_names(&self) -> Vec<&str> {
        self.events
            .iter()
            .map(|event| event.name.as_str())
            .collect()
    }

    pub fn states_for_select(&self) -> Vec<(String, String)>
    where
        S: fmt::Display,
    {
        self.states.iter().map(StateDef::for_select).collect()
    }

    /// All distinct source states of transitions that lead to `state`.
    ///
    /// When `event` is given, only transitions of that event are considered.
    pub fn from_states_for_state(&self, state: &S, event: Option<&str>) -> Vec<S>
    where
        S: Clone + PartialEq,
    {
        let mut out = Vec::new();
        for event_def in &self.events {
            if event.is_some_and(|name| name != event_def.name) {
                continue;
            }
            for transition in &event_def.transitions {
                if transition.matches_target(state) {
                    for from in &transition.from_states {
                        if !out.contains(from) {
                            out.push(from.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// Event reader method name, including the AASM namespace suffix.
    pub fn event_method_name(&self, event: &str) -> String {
        match self.config.namespace.suffix(&self.config.machine_name) {
            Some(namespace) => format!("{event}_{namespace}"),
            None => event.to_string(),
        }
    }

    /// State predicate method name, including the AASM namespace prefix.
    pub fn state_method_name(&self, state: &S) -> String
    where
        S: fmt::Display,
    {
        match self.config.namespace.suffix(&self.config.machine_name) {
            Some(namespace) => format!("{namespace}_{state}?"),
            None => format!("{state}?"),
        }
    }

    /// Constant name for a state, including an optional namespace.
    pub fn state_constant_name(&self, state: &S) -> String
    where
        S: fmt::Display,
    {
        let state_name = state.to_string().to_uppercase();
        match self.config.namespace.suffix(&self.config.machine_name) {
            Some(namespace) => {
                format!("STATE_{}_{}", namespace.to_uppercase(), state_name)
            }
            None => format!("STATE_{state_name}"),
        }
    }

    /// Name of the source column for this machine.
    pub fn column(&self) -> &str {
        &self.config.column
    }

    fn state_mut(&mut self, name: &S) -> Option<&mut StateDef<S, C>>
    where
        S: PartialEq,
    {
        self.states.iter_mut().find(|state| &state.name == name)
    }

    fn event_index(&self, name: &str) -> Option<usize> {
        self.events.iter().position(|event| event.name == name)
    }
}

impl<S: fmt::Debug, C> fmt::Debug for MachineDefinition<S, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MachineDefinition")
            .field("states", &self.states)
            .field("events", &self.events)
            .field("initial_state", &self.initial_state)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

/// Builder for a full state machine.
///
/// The builder consumes and returns itself, so a machine can be declared as
/// one fluent expression. States are added with [`state`](Self::state) or
/// [`state_with`](Self::state_with), events with [`event`](Self::event) or
/// [`event_with`](Self::event_with).
pub struct MachineBuilder<S, C = ()> {
    states: Vec<StateDef<S, C>>,
    events: Vec<EventDef<S, C>>,
    initial_state: Option<S>,
    initial_state_fn: Option<InitialStateFn<S, C>>,
    config: MachineConfig,
    column_set: bool,
    global_callbacks: Callbacks<S, C>,
    timestamp_callback: Option<TimestampCallback<S, C>>,
    event_fired_hook: Option<EventFiredHook<C, S>>,
    event_failed_hook: Option<EventFailedHook<C, S>>,
}

impl<S, C> Default for MachineBuilder<S, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, C> MachineBuilder<S, C> {
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
            events: Vec::new(),
            initial_state: None,
            initial_state_fn: None,
            config: MachineConfig::default(),
            column_set: false,
            global_callbacks: Callbacks::default(),
            timestamp_callback: None,
            event_fired_hook: None,
            event_failed_hook: None,
        }
    }

    pub fn machine_name(mut self, name: impl Into<String>) -> Self {
        self.config.machine_name = name.into();
        self
    }

    /// Set the column name explicitly. Without this call the column is
    /// `aasm_state` for the default machine and the machine name otherwise.
    pub fn column(mut self, column: impl Into<String>) -> Self {
        self.config.column = column.into();
        self.column_set = true;
        self
    }

    pub fn whiny_transitions(mut self, whiny: bool) -> Self {
        self.config.whiny_transitions = whiny;
        self
    }

    /// Shorthand for [`whiny_transitions`](Self::whiny_transitions).
    pub fn whiny(self, whiny: bool) -> Self {
        self.whiny_transitions(whiny)
    }

    pub fn create_scopes(mut self, create: bool) -> Self {
        self.config.create_scopes = create;
        self
    }

    pub fn whiny_persistence(mut self, whiny: bool) -> Self {
        self.config.whiny_persistence = whiny;
        self
    }

    pub fn skip_validation_on_save(mut self, skip: bool) -> Self {
        self.config.skip_validation_on_save = skip;
        self
    }

    pub fn use_transactions(mut self, use_transactions: bool) -> Self {
        self.config.use_transactions = use_transactions;
        self
    }

    pub fn requires_new_transaction(mut self, requires_new: bool) -> Self {
        self.config.requires_new_transaction = requires_new;
        self
    }

    pub fn requires_lock(mut self, requires_lock: bool) -> Self {
        self.config.requires_lock = requires_lock;
        self
    }

    pub fn timestamps(mut self, timestamps: bool) -> Self {
        self.config.timestamps = timestamps;
        self
    }

    pub fn no_direct_assignment(mut self, forbid: bool) -> Self {
        self.config.no_direct_assignment = forbid;
        self
    }

    pub fn namespace(mut self, namespace: Namespace) -> Self {
        self.config.namespace = namespace;
        self
    }

    /// Use a custom namespace prefix/suffix string.
    pub fn namespace_named(mut self, namespace: impl Into<String>) -> Self {
        self.config.namespace = Namespace::Named(namespace.into());
        self
    }

    pub fn enum_name(mut self, name: impl Into<String>) -> Self {
        self.config.enum_name = Some(name.into());
        self
    }

    pub fn hide_warnings(mut self, hide: bool) -> Self {
        self.config.hide_warnings = hide;
        self
    }

    /// Set the initial state explicitly. A state marked `initial(true)` also
    /// sets it; otherwise the first defined state is the initial state.
    pub fn initial_state(mut self, state: S) -> Self {
        self.initial_state = Some(state);
        self.initial_state_fn = None;
        self
    }

    /// Choose the initial state from the machine's context, like an AASM
    /// `initial_state Proc.new { |record| ... }`.
    pub fn initial_state_with<F>(mut self, resolver: F) -> Self
    where
        F: Fn(&C) -> S + 'static,
    {
        self.initial_state_fn = Some(Box::new(resolver));
        self
    }

    pub fn config(mut self, config: MachineConfig) -> Self {
        self.column_set = true;
        self.config = config;
        self
    }

    /// Register an event-fired hook, matching `aasm_event_fired`.
    pub fn on_event_fired<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b, 'c, 'd> FnMut(&'a mut C, &'b str, &'c S, &'d S) + 'static,
    {
        self.event_fired_hook = Some(Box::new(hook));
        self
    }

    /// Register an event-failed hook, matching `aasm_event_failed`.
    pub fn on_event_failed<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b str, &'c S) + 'static,
    {
        self.event_failed_hook = Some(Box::new(hook));
        self
    }

    /// Register the sink used by the `timestamps` option. AASM tries to set
    /// `[state]_at` on the record; Rust callers write their own timestamp here.
    pub fn on_timestamp<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b> FnMut(&'a mut C, &'b S) + 'static,
    {
        self.timestamp_callback = Some(Box::new(hook));
        self
    }
}

impl<S: fmt::Display + Clone + PartialEq, C> MachineBuilder<S, C> {
    /// Add a state with default options.
    pub fn state(self, name: S) -> Self {
        self.state_with(name, |state| state)
    }

    /// Add a state and configure its display name, initial flag and callbacks.
    pub fn state_with<F>(mut self, name: S, configure: F) -> Self
    where
        F: FnOnce(StateBuilder<S, C>) -> StateBuilder<S, C>,
    {
        let builder = configure(StateBuilder::new(name));
        let display_name = builder
            .display
            .unwrap_or_else(|| humanize(&builder.name.to_string()));
        let state = StateDef {
            name: builder.name,
            display_name,
            callbacks: builder.callbacks,
        };
        if builder.initial == Some(true) || self.initial_state.is_none() {
            self.initial_state = Some(state.name.clone());
        }
        if let Some(index) = self.states.iter().position(|item| item.name == state.name) {
            self.states.remove(index);
        }
        self.states.push(state);
        self
    }

    /// Add an event with default options.
    pub fn event(self, name: &str) -> Self {
        self.event_with(name, |event| event)
    }

    /// Add an event and configure its callbacks, guards and transitions.
    pub fn event_with<F>(mut self, name: &str, configure: F) -> Self
    where
        F: FnOnce(EventBuilder<S, C>) -> EventBuilder<S, C>,
    {
        let event = configure(EventBuilder::new(name)).finish();
        if let Some(index) = self.events.iter().position(|item| item.name == event.name) {
            self.events[index] = event;
        } else {
            self.events.push(event);
        }
        self
    }
}

impl<S, C> MachineBuilder<S, C> {
    /// Add a callback for an arbitrary global phase.
    pub fn global_callback<F>(mut self, phase: CallbackPhase, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callbacks.push(phase, func);
        self
    }

    pub fn before_all_events<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::BeforeAllEvents, func)
    }

    pub fn after_all_events<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::AfterAllEvents, func)
    }

    pub fn after_all_transitions<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::AfterAllTransitions, func)
    }

    pub fn error_on_all_events<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::ErrorOnAllEvents, func)
    }

    pub fn ensure_on_all_events<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::EnsureOnAllEvents, func)
    }

    pub fn before_all_transactions<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::BeforeAllTransactions, func)
    }

    pub fn after_all_transactions<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::AfterAllTransactions, func)
    }

    pub fn after_all_commits<F>(self, func: F) -> Self
    where
        F: for<'a, 'b, 'c> FnMut(&'a mut C, &'b EventContext<'c, S>) -> Result<(), CallbackError>
            + 'static,
    {
        self.global_callback(CallbackPhase::AfterAllCommits, func)
    }

    /// Finish building the definition. An empty state list is accepted here;
    /// [`Fsm::new`] then returns [`MachineError::NoStates`].
    pub fn build(mut self) -> MachineDefinition<S, C> {
        if !self.column_set {
            self.config.column = if self.config.machine_name == "default" {
                "aasm_state".to_string()
            } else {
                self.config.machine_name.clone()
            };
        }
        MachineDefinition {
            states: self.states,
            events: self.events,
            initial_state: self.initial_state,
            initial_state_fn: self.initial_state_fn,
            config: self.config,
            global_callbacks: self.global_callbacks,
            timestamp_callback: self.timestamp_callback,
            event_fired_hook: self.event_fired_hook,
            event_failed_hook: self.event_failed_hook,
        }
    }
}

/// Errors from the full-featured machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineError<S> {
    NoStates,
    UndefinedState(S),
    UnknownEvent(String),
    InvalidTransition {
        from: S,
        event: String,
        failures: Vec<String>,
        message: String,
    },
    Callback {
        event: String,
        message: String,
    },
    Persistence(String),
    NoDirectAssignment,
}

impl<S: fmt::Display> fmt::Display for MachineError<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MachineError::NoStates => write!(f, "No states are defined"),
            MachineError::UndefinedState(state) => {
                write!(f, "State :{state} doesn't exist")
            }
            MachineError::UnknownEvent(event) => {
                write!(f, "Event :{event} doesn't exist")
            }
            MachineError::InvalidTransition {
                from,
                event,
                failures,
                message,
            } => {
                let suffix = if failures.is_empty() {
                    String::new()
                } else {
                    format!(" Failed callback(s): {failures:?}.")
                };
                if message.is_empty() {
                    write!(
                        f,
                        "Event '{event}' cannot transition from '{from}'.{suffix}"
                    )
                } else {
                    write!(f, "{message}")
                }
            }
            MachineError::Callback { event, message } => {
                write!(f, "Event '{event}' failed: {message}")
            }
            MachineError::Persistence(message) => {
                write!(f, "Persistence failed: {message}")
            }
            MachineError::NoDirectAssignment => write!(
                f,
                "direct assignment of AASM column has been disabled (see AASM configuration for this class)"
            ),
        }
    }
}

impl<S: fmt::Debug + fmt::Display> std::error::Error for MachineError<S> {}

/// The result of firing an event on a full-featured machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FireOutcome<S> {
    /// The transition completed. `persisted` is true for a persisted fire.
    Transitioned { from: S, to: S, persisted: bool },
    /// The event was not allowed and the machine is not whiny.
    NotAllowed {
        from: S,
        event: String,
        failures: Vec<String>,
    },
    /// Persistence returned `Ok(false)` and the transition rolled back.
    PersistenceFailed { from: S, to: S },
    /// A callback failed, and an error callback handled the failure.
    ErrorHandled { message: String },
}

/// One currently allowed event and target state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermittedTransition<S> {
    pub event: String,
    pub state: S,
}

/// A state machine with a context record, guards, callbacks and persistence.
///
/// `Fsm` mirrors AASM's instance behaviour. The current state lives in `S`,
/// user data lives in `C`, and guards and callbacks receive `&C` or `&mut C`
/// plus an [`EventContext`]. Use [`MachineBuilder`] to define states and
/// events, then [`Fsm::new`] or [`Fsm::with_state`] to create the runtime.
pub struct Fsm<S, C = ()> {
    definition: MachineDefinition<S, C>,
    state: S,
    context: C,
    from_state: Option<S>,
    to_state: Option<S>,
    current_event: Option<String>,
    last_failures: Vec<String>,
    history: Vec<HistoryEntry<S>>,
    persistence: Option<Box<dyn Persistence<C, S>>>,
}

impl<S, C> fmt::Debug for Fsm<S, C>
where
    S: fmt::Debug,
    C: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fsm")
            .field("state", &self.state)
            .field("context", &self.context)
            .field("from_state", &self.from_state)
            .field("to_state", &self.to_state)
            .field("current_event", &self.current_event)
            .field("last_failures", &self.last_failures)
            .field("history", &self.history)
            .finish_non_exhaustive()
    }
}

impl<S, C> Fsm<S, C>
where
    S: Clone + PartialEq + fmt::Display + 'static,
    C: 'static,
{
    /// Create a machine in its initial state. Initial-state callbacks run only
    /// when [`enter_initial_state`](Self::enter_initial_state) is called.
    pub fn new(definition: MachineDefinition<S, C>, context: C) -> Result<Self, MachineError<S>> {
        let initial = definition
            .resolve_initial(&context)
            .ok_or(MachineError::NoStates)?;
        Self::with_state(definition, context, initial)
    }

    /// Create a machine in an explicitly chosen state without running entry
    /// callbacks. Useful for restoring a persisted state.
    pub fn with_state(
        definition: MachineDefinition<S, C>,
        context: C,
        state: S,
    ) -> Result<Self, MachineError<S>> {
        if definition.state(&state).is_none() {
            return Err(MachineError::UndefinedState(state));
        }
        Ok(Self {
            definition,
            state,
            context,
            from_state: None,
            to_state: None,
            current_event: None,
            last_failures: Vec::new(),
            history: Vec::new(),
            persistence: None,
        })
    }

    /// Install a persistence adapter used by `fire_persisted*`.
    pub fn set_persistence<P>(&mut self, persistence: P)
    where
        P: Persistence<C, S> + 'static,
    {
        self.persistence = Some(Box::new(persistence));
    }

    /// Clear the installed persistence adapter.
    pub fn clear_persistence(&mut self) {
        self.persistence = None;
    }

    /// Load a saved state through the installed persistence adapter.
    ///
    /// Returns `Ok(true)` when a saved state was loaded, `Ok(false)` when the
    /// adapter had no saved state, and an error for an unknown state.
    pub fn load_persisted_state(&mut self) -> Result<bool, MachineError<S>> {
        let Self {
            persistence,
            context,
            definition,
            state,
            ..
        } = self;
        let Some(persistence) = persistence.as_mut() else {
            return Ok(false);
        };
        let Some(loaded) = persistence.load(context) else {
            return Ok(false);
        };
        if definition.state(&loaded).is_none() {
            return Err(MachineError::UndefinedState(loaded));
        }
        *state = loaded;
        Ok(true)
    }

    pub fn definition(&self) -> &MachineDefinition<S, C> {
        &self.definition
    }

    pub fn state(&self) -> &S {
        &self.state
    }

    pub fn is(&self, state: &S) -> bool {
        &self.state == state
    }

    pub fn context(&self) -> &C {
        &self.context
    }

    pub fn context_mut(&mut self) -> &mut C {
        &mut self.context
    }

    pub fn into_parts(self) -> (MachineDefinition<S, C>, C, S) {
        (self.definition, self.context, self.state)
    }

    pub fn from_state(&self) -> Option<&S> {
        self.from_state.as_ref()
    }

    pub fn to_state(&self) -> Option<&S> {
        self.to_state.as_ref()
    }

    pub fn current_event(&self) -> Option<&str> {
        self.current_event.as_deref()
    }

    /// Guard/callback labels from the most recent failed transition checks.
    pub fn last_failures(&self) -> &[String] {
        &self.last_failures
    }

    /// Successful transitions made by this machine, oldest first.
    pub fn history(&self) -> &[HistoryEntry<S>] {
        &self.history
    }

    pub fn states(&self) -> &[StateDef<S, C>] {
        self.definition.states()
    }

    pub fn events(&self) -> &[EventDef<S, C>] {
        self.definition.events()
    }

    pub fn state_def(&self, name: &S) -> Option<&StateDef<S, C>> {
        self.definition.state(name)
    }

    pub fn event_def(&self, name: &str) -> Option<&EventDef<S, C>> {
        self.definition.event(name)
    }

    pub fn human_state(&self) -> String {
        self.state_def(&self.state)
            .map(|state| state.display_name.clone())
            .unwrap_or_else(|| self.state.to_string())
    }

    pub fn display_name_for_state(&self, state: &S) -> Option<&str> {
        self.state_def(state)
            .map(|state| state.display_name.as_str())
    }

    pub fn states_for_select(&self) -> Vec<(String, String)> {
        self.definition.states_for_select()
    }

    pub fn from_states_for_state(&self, state: &S, event: Option<&str>) -> Vec<S> {
        self.definition.from_states_for_state(state, event)
    }

    /// Assign the state directly, without callbacks or persistence.
    pub fn set_state_direct(&mut self, state: S) -> Result<(), MachineError<S>> {
        if self.definition.config.no_direct_assignment {
            return Err(MachineError::NoDirectAssignment);
        }
        if self.definition.state(&state).is_none() {
            return Err(MachineError::UndefinedState(state));
        }
        self.state = state;
        Ok(())
    }

    /// Run the initial state's `before_enter` and `after_enter` callbacks and
    /// enter that state, matching AASM's `aasm.enter_initial_state`.
    pub fn enter_initial_state(&mut self) -> Result<(), MachineError<S>> {
        let initial = self
            .definition
            .resolve_initial(&self.context)
            .ok_or(MachineError::NoStates)?;
        if self.definition.state(&initial).is_none() {
            return Err(MachineError::UndefinedState(initial));
        }
        let from = initial.clone();
        let to = initial.clone();
        let event_name = "";
        let current_event = "";
        let args: &[Arg] = &[];
        let before = EventContext {
            event: event_name,
            current_event,
            from: &from,
            to: &to,
            args,
            phase: CallbackPhase::BeforeEnter,
            persisted: false,
            error: None,
        };
        if let Err(error) = self.invoke_state_cb(&initial, CallbackPhase::BeforeEnter, &before) {
            return Err(MachineError::Callback {
                event: String::new(),
                message: callback_message(error),
            });
        }
        self.state = initial.clone();
        self.from_state = Some(from.clone());
        self.to_state = Some(to.clone());
        let after = EventContext {
            phase: CallbackPhase::AfterEnter,
            ..before
        };
        if let Err(error) = self.invoke_state_cb(&initial, CallbackPhase::AfterEnter, &after) {
            return Err(MachineError::Callback {
                event: String::new(),
                message: callback_message(error),
            });
        }
        Ok(())
    }

    fn invoke_global(
        &mut self,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<(), CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        definition.global_callbacks.run(phase, context, event)
    }

    fn invoke_global_error(
        &mut self,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<bool, CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        definition.global_callbacks.run_error(phase, context, event)
    }

    fn invoke_event_cb(
        &mut self,
        event_index: usize,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<(), CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        definition.events[event_index]
            .callbacks
            .run(phase, context, event)
    }

    fn invoke_event_error(
        &mut self,
        event_index: usize,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<bool, CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        definition.events[event_index]
            .callbacks
            .run_error(phase, context, event)
    }

    fn invoke_transition_cb(
        &mut self,
        event_index: usize,
        transition_index: usize,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<(), CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        definition.events[event_index].transitions[transition_index]
            .callbacks
            .run(phase, context, event)
    }

    fn invoke_state_cb(
        &mut self,
        state: &S,
        phase: CallbackPhase,
        event: &EventContext<S>,
    ) -> Result<(), CallbackError> {
        let Self {
            definition,
            context,
            ..
        } = self;
        match definition.state_mut(state) {
            Some(state_def) => state_def.callbacks.run(phase, context, event),
            None => Ok(()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn transition_allowed(
        &self,
        event_index: usize,
        transition_index: usize,
        from: &S,
        to: &S,
        args: &[Arg],
        current_event: &str,
        persisted: bool,
        failures: &mut Vec<String>,
    ) -> bool {
        let event_def = &self.definition.events[event_index];
        let transition = &event_def.transitions[transition_index];
        let event_name = event_def.name.as_str();
        for guard in &event_def.guards {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from,
                to,
                args,
                phase: CallbackPhase::Guard,
                persisted,
                error: None,
            };
            if !(guard.func)(&self.context, &event_ctx) {
                failures.push(guard.label.clone());
                return false;
            }
        }
        for guard in &transition.guards {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from,
                to,
                args,
                phase: CallbackPhase::Guard,
                persisted,
                error: None,
            };
            if !(guard.func)(&self.context, &event_ctx) {
                failures.push(guard.label.clone());
                return false;
            }
        }
        for guard in &transition.unless_guards {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from,
                to,
                args,
                phase: CallbackPhase::UnlessGuard,
                persisted,
                error: None,
            };
            if (guard.func)(&self.context, &event_ctx) {
                failures.push(guard.label.clone());
                return false;
            }
        }
        for guard in &event_def.unless_guards {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from,
                to,
                args,
                phase: CallbackPhase::UnlessGuard,
                persisted,
                error: None,
            };
            if (guard.func)(&self.context, &event_ctx) {
                failures.push(guard.label.clone());
                return false;
            }
        }
        true
    }

    /// True when the event exists and a matching transition's guards pass.
    pub fn may_fire(&self, event: &str, args: &[Arg]) -> bool {
        self.may_fire_to(event, None, args)
    }

    /// True when the event can fire to `target` (or any target when `None`).
    pub fn may_fire_to(&self, event: &str, target: Option<&S>, args: &[Arg]) -> bool {
        let Some(event_index) = self.definition.event_index(event) else {
            return false;
        };
        let event_def = &self.definition.events[event_index];
        for (transition_index, transition) in event_def.transitions.iter().enumerate() {
            if !transition.matches_from(&self.state) {
                continue;
            }
            let to = match target {
                Some(target) => {
                    if !transition.matches_target(target) {
                        continue;
                    }
                    target
                }
                None => transition.to(),
            };
            let mut failures = Vec::new();
            if self.transition_allowed(
                event_index,
                transition_index,
                &self.state,
                to,
                args,
                &event_def.name,
                false,
                &mut failures,
            ) {
                return true;
            }
        }
        false
    }

    pub fn can_fire(&self, event: &str, args: &[Arg]) -> bool {
        self.may_fire(event, args)
    }

    /// Events with at least one transition from the current state.
    pub fn events_from_current(&self) -> Vec<String> {
        self.definition
            .events
            .iter()
            .filter(|event| event.has_transitions_from_state(&self.state))
            .map(|event| event.name.clone())
            .collect()
    }

    /// Filter events from a state, optionally by whether guards permit them.
    pub fn events_from_state(
        &self,
        state: &S,
        permitted: Option<bool>,
        reject: &[String],
        args: &[Arg],
    ) -> Vec<String> {
        let mut out = Vec::new();
        for (event_index, event_def) in self.definition.events.iter().enumerate() {
            if !event_def.has_transitions_from_state(state) || reject.contains(&event_def.name) {
                continue;
            }
            if let Some(want_permitted) = permitted {
                let mut any_allowed = false;
                for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                    if !transition.matches_from(state) {
                        continue;
                    }
                    let mut failures = Vec::new();
                    if self.transition_allowed(
                        event_index,
                        transition_index,
                        state,
                        transition.to(),
                        args,
                        &event_def.name,
                        false,
                        &mut failures,
                    ) {
                        any_allowed = true;
                        break;
                    }
                }
                if any_allowed != want_permitted {
                    continue;
                }
            }
            out.push(event_def.name.clone());
        }
        out
    }

    pub fn permitted_events(&self, args: &[Arg]) -> Vec<String> {
        self.events_from_state(&self.state, Some(true), &[], args)
    }

    pub fn non_permitted_events(&self, args: &[Arg]) -> Vec<String> {
        self.events_from_state(&self.state, Some(false), &[], args)
    }

    pub fn allowed_events(&self, args: &[Arg]) -> Vec<String> {
        self.permitted_events(args)
    }

    /// List every currently allowed event and target state pair.
    pub fn permitted_transitions(&self, args: &[Arg]) -> Vec<PermittedTransition<S>> {
        let mut out = Vec::new();
        for (event_index, event_def) in self.definition.events.iter().enumerate() {
            for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                if !transition.matches_from(&self.state) {
                    continue;
                }
                for target in &transition.targets {
                    let mut failures = Vec::new();
                    if self.transition_allowed(
                        event_index,
                        transition_index,
                        &self.state,
                        target,
                        args,
                        &event_def.name,
                        false,
                        &mut failures,
                    ) {
                        out.push(PermittedTransition {
                            event: event_def.name.clone(),
                            state: target.clone(),
                        });
                    }
                }
            }
        }
        out
    }

    /// States reachable through permitted events, in state definition order.
    pub fn permitted_states(&self, args: &[Arg]) -> Vec<&StateDef<S, C>> {
        let mut targets: Vec<S> = Vec::new();
        for (event_index, event_def) in self.definition.events.iter().enumerate() {
            let mut first_allowed: Option<usize> = None;
            for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                if !transition.matches_from(&self.state) {
                    continue;
                }
                let mut failures = Vec::new();
                if self.transition_allowed(
                    event_index,
                    transition_index,
                    &self.state,
                    transition.to(),
                    args,
                    &event_def.name,
                    false,
                    &mut failures,
                ) {
                    first_allowed = Some(transition_index);
                    break;
                }
            }
            if let Some(index) = first_allowed {
                for target in &event_def.transitions[index].targets {
                    if !targets.contains(target) {
                        targets.push(target.clone());
                    }
                }
            }
        }
        self.definition
            .states
            .iter()
            .filter(|state| targets.contains(&state.name))
            .collect()
    }

    /// States that only blocked events would reach, in state definition order.
    pub fn non_permitted_states(&self, args: &[Arg]) -> Vec<&StateDef<S, C>> {
        let mut targets: Vec<S> = Vec::new();
        for (event_index, event_def) in self.definition.events.iter().enumerate() {
            let mut any_allowed = false;
            for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                if !transition.matches_from(&self.state) {
                    continue;
                }
                let mut failures = Vec::new();
                if self.transition_allowed(
                    event_index,
                    transition_index,
                    &self.state,
                    transition.to(),
                    args,
                    &event_def.name,
                    false,
                    &mut failures,
                ) {
                    any_allowed = true;
                    break;
                }
            }
            if any_allowed {
                continue;
            }
            for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                if !transition.matches_from(&self.state) {
                    continue;
                }
                let mut failures = Vec::new();
                if !self.transition_allowed(
                    event_index,
                    transition_index,
                    &self.state,
                    transition.to(),
                    args,
                    &event_def.name,
                    false,
                    &mut failures,
                ) {
                    for target in &transition.targets {
                        if !targets.contains(target) {
                            targets.push(target.clone());
                        }
                    }
                    break;
                }
            }
        }
        self.definition
            .states
            .iter()
            .filter(|state| targets.contains(&state.name))
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn invoke_ensure(
        &mut self,
        event_index: usize,
        event_name: &str,
        current_event: &str,
        from: &S,
        to: &S,
        args: &[Arg],
        persisted: bool,
    ) -> Result<(), MachineError<S>> {
        let event_ctx = EventContext {
            event: event_name,
            current_event,
            from,
            to,
            args,
            phase: CallbackPhase::Ensure,
            persisted,
            error: None,
        };
        if let Err(error) = self.invoke_event_cb(event_index, CallbackPhase::Ensure, &event_ctx) {
            return Err(MachineError::Callback {
                event: event_name.to_string(),
                message: callback_message(error),
            });
        }
        let global_ctx = EventContext {
            phase: CallbackPhase::EnsureOnAllEvents,
            ..event_ctx
        };
        if let Err(error) = self.invoke_global(CallbackPhase::EnsureOnAllEvents, &global_ctx) {
            return Err(MachineError::Callback {
                event: event_name.to_string(),
                message: callback_message(error),
            });
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn fail_event(
        &mut self,
        event_index: usize,
        event_name: &str,
        current_event: &str,
        from: &S,
        to: &S,
        args: &[Arg],
        persisted: bool,
        message: String,
        external: MachineError<S>,
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        let error_ctx = EventContext {
            event: event_name,
            current_event,
            from,
            to,
            args,
            phase: CallbackPhase::Error,
            persisted,
            error: Some(message.as_str()),
        };
        let handled = match self.invoke_event_error(event_index, CallbackPhase::Error, &error_ctx) {
            Ok(true) => Ok(true),
            Ok(false) => {
                let global_ctx = EventContext {
                    phase: CallbackPhase::ErrorOnAllEvents,
                    ..error_ctx
                };
                self.invoke_global_error(CallbackPhase::ErrorOnAllEvents, &global_ctx)
            }
            Err(error) => Err(error),
        };
        self.invoke_ensure(
            event_index,
            event_name,
            current_event,
            from,
            to,
            args,
            persisted,
        )?;
        match handled {
            Err(error) => Err(MachineError::Callback {
                event: event_name.to_string(),
                message: callback_message(error),
            }),
            Ok(true) => Ok(FireOutcome::ErrorHandled { message }),
            Ok(false) => Err(external),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn callback_failure(
        &mut self,
        event_index: usize,
        event_name: &str,
        current_event: &str,
        from: &S,
        to: &S,
        args: &[Arg],
        persisted: bool,
        error: CallbackError,
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        let message = callback_message(error);
        let external = MachineError::Callback {
            event: event_name.to_string(),
            message: message.clone(),
        };
        self.fail_event(
            event_index,
            event_name,
            current_event,
            from,
            to,
            args,
            persisted,
            message,
            external,
        )
    }

    fn record_event_fired(&mut self, event_name: &str, from: &S, to: &S) {
        let Self {
            definition,
            context,
            ..
        } = self;
        if let Some(hook) = definition.event_fired_hook.as_mut() {
            hook(context, event_name, from, to);
        }
    }

    fn record_event_failed(&mut self, event_name: &str, from: &S) {
        let Self {
            definition,
            context,
            ..
        } = self;
        if let Some(hook) = definition.event_failed_hook.as_mut() {
            hook(context, event_name, from);
        }
    }

    /// Fire an event without persistence semantics. Boolean `success` and
    /// `before_success` callbacks do not run, matching a non-bang AASM call.
    pub fn fire(&mut self, event: &str, args: &[Arg]) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_internal(event, None, args, false)
    }

    /// Fire an event towards a specific target state. This replaces AASM's
    /// convention of making the first Ruby argument a state name.
    pub fn fire_to(
        &mut self,
        event: &str,
        target: Option<&S>,
        args: &[Arg],
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_to_state(event, target, args, false)
    }

    /// Fire a persisted (bang) event. Persistence is called when installed,
    /// state and transition `success` callbacks run, and transaction and
    /// commit callbacks run around the event.
    pub fn fire_persisted(
        &mut self,
        event: &str,
        args: &[Arg],
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_internal(event, None, args, true)
    }

    pub fn fire_persisted_to(
        &mut self,
        event: &str,
        target: Option<&S>,
        args: &[Arg],
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_to_state(event, target, args, true)
    }

    /// Alias for [`fire`](Self::fire), for callers used to `aasm.fire`.
    pub fn fire_event(
        &mut self,
        event: &str,
        args: &[Arg],
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire(event, args)
    }

    /// Alias for [`fire_persisted`](Self::fire_persisted).
    pub fn fire_event_persisted(
        &mut self,
        event: &str,
        args: &[Arg],
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_persisted(event, args)
    }

    fn fire_to_state(
        &mut self,
        event: &str,
        target: Option<&S>,
        args: &[Arg],
        persisted: bool,
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        self.fire_internal(event, target, args, persisted)
    }

    fn fire_internal(
        &mut self,
        event: &str,
        target: Option<&S>,
        args: &[Arg],
        persisted: bool,
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        let Some(event_index) = self.definition.event_index(event) else {
            let name = if persisted {
                format!("{event}!")
            } else {
                event.to_string()
            };
            return Err(MachineError::UnknownEvent(name));
        };
        let event_name = self.definition.events[event_index].name.clone();
        let current_event = if persisted {
            format!("{event_name}!")
        } else {
            event_name.clone()
        };
        self.current_event = Some(current_event.clone());
        self.last_failures.clear();
        let old_state = self.state.clone();
        let tx_to = old_state.clone();

        if persisted {
            let before_tx = EventContext {
                event: &event_name,
                current_event: &current_event,
                from: &old_state,
                to: &tx_to,
                args,
                phase: CallbackPhase::BeforeTransaction,
                persisted: true,
                error: None,
            };
            if let Err(error) =
                self.invoke_event_cb(event_index, CallbackPhase::BeforeTransaction, &before_tx)
            {
                return Err(MachineError::Callback {
                    event: event_name,
                    message: callback_message(error),
                });
            }
            let before_all = EventContext {
                phase: CallbackPhase::BeforeAllTransactions,
                ..before_tx
            };
            if let Err(error) =
                self.invoke_global(CallbackPhase::BeforeAllTransactions, &before_all)
            {
                return Err(MachineError::Callback {
                    event: event_name,
                    message: callback_message(error),
                });
            }
        }

        let result = self.fire_core(
            event_index,
            &event_name,
            &current_event,
            target,
            args,
            persisted,
        );

        if persisted {
            let committed_to = match &result {
                Ok(FireOutcome::Transitioned { to, .. }) => Some(to.clone()),
                _ => None,
            };
            let mut after_commit_error = None;
            if let Some(to) = committed_to.as_ref() {
                let after_commit = EventContext {
                    event: &event_name,
                    current_event: &current_event,
                    from: &old_state,
                    to,
                    args,
                    phase: CallbackPhase::AfterCommit,
                    persisted: true,
                    error: None,
                };
                if let Err(error) =
                    self.invoke_event_cb(event_index, CallbackPhase::AfterCommit, &after_commit)
                {
                    after_commit_error = Some(MachineError::Callback {
                        event: event_name.clone(),
                        message: callback_message(error),
                    });
                } else {
                    let after_all = EventContext {
                        phase: CallbackPhase::AfterAllCommits,
                        ..after_commit
                    };
                    if let Err(error) =
                        self.invoke_global(CallbackPhase::AfterAllCommits, &after_all)
                    {
                        after_commit_error = Some(MachineError::Callback {
                            event: event_name.clone(),
                            message: callback_message(error),
                        });
                    }
                }
            }
            let tx_to = committed_to.unwrap_or(old_state.clone());
            let after_tx = EventContext {
                event: &event_name,
                current_event: &current_event,
                from: &old_state,
                to: &tx_to,
                args,
                phase: CallbackPhase::AfterTransaction,
                persisted: true,
                error: None,
            };
            let mut after_tx_error = None;
            if let Err(error) =
                self.invoke_event_cb(event_index, CallbackPhase::AfterTransaction, &after_tx)
            {
                after_tx_error = Some(MachineError::Callback {
                    event: event_name.clone(),
                    message: callback_message(error),
                });
            } else {
                let after_all = EventContext {
                    phase: CallbackPhase::AfterAllTransactions,
                    ..after_tx
                };
                if let Err(error) =
                    self.invoke_global(CallbackPhase::AfterAllTransactions, &after_all)
                {
                    after_tx_error = Some(MachineError::Callback {
                        event: event_name.clone(),
                        message: callback_message(error),
                    });
                }
            }
            if let Some(error) = after_tx_error {
                return Err(error);
            }
            if let Some(error) = after_commit_error {
                return Err(error);
            }
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn fire_core(
        &mut self,
        event_index: usize,
        event_name: &str,
        current_event: &str,
        target: Option<&S>,
        args: &[Arg],
        persisted: bool,
    ) -> Result<FireOutcome<S>, MachineError<S>> {
        let old_state = self.state.clone();
        self.from_state = Some(old_state.clone());
        self.to_state = None;

        // before_all_events, then event before
        {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from: &old_state,
                to: &old_state,
                args,
                phase: CallbackPhase::BeforeAllEvents,
                persisted,
                error: None,
            };
            if let Err(error) = self.invoke_global(CallbackPhase::BeforeAllEvents, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &old_state,
                    &old_state,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::Before,
                ..event_ctx
            };
            if let Err(error) = self.invoke_event_cb(event_index, CallbackPhase::Before, &event_ctx)
            {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &old_state,
                    &old_state,
                    args,
                    persisted,
                    error,
                );
            }
        }

        // Select the first transition whose guards all pass.
        let current = self.state.clone();
        let mut failures_all: Vec<String> = Vec::new();
        let mut chosen: Option<(usize, S, S, Vec<String>)> = None;
        {
            let event_def = &self.definition.events[event_index];
            for (transition_index, transition) in event_def.transitions.iter().enumerate() {
                if !transition.matches_from(&current) {
                    continue;
                }
                let to = match target {
                    Some(target) => {
                        if !transition.matches_target(target) {
                            continue;
                        }
                        target.clone()
                    }
                    None => transition.to().clone(),
                };
                let mut failures = Vec::new();
                if self.transition_allowed(
                    event_index,
                    transition_index,
                    &current,
                    &to,
                    args,
                    current_event,
                    persisted,
                    &mut failures,
                ) {
                    chosen = Some((
                        transition_index,
                        current.clone(),
                        to,
                        std::mem::take(&mut failures_all),
                    ));
                    break;
                }
                failures_all.extend(failures);
            }
        }
        let Some((transition_index, from, to, prior_failures)) = chosen else {
            self.last_failures = failures_all.clone();
            self.record_event_failed(event_name, &old_state);
            self.invoke_ensure(
                event_index,
                event_name,
                current_event,
                &old_state,
                &old_state,
                args,
                persisted,
            )?;
            if self.definition.config.whiny_transitions {
                let suffix = if failures_all.is_empty() {
                    String::new()
                } else {
                    format!(" Failed callback(s): {failures_all:?}.")
                };
                let message =
                    format!("Event '{event_name}' cannot transition from '{old_state}'.{suffix}");
                return Err(MachineError::InvalidTransition {
                    from: old_state,
                    event: event_name.to_string(),
                    failures: failures_all,
                    message,
                });
            }
            return Ok(FireOutcome::NotAllowed {
                from: old_state,
                event: event_name.to_string(),
                failures: failures_all,
            });
        };
        self.last_failures = prior_failures;
        self.from_state = Some(from.clone());
        self.to_state = Some(to.clone());
        if self.definition.state(&to).is_none() {
            let message = format!("State :{to} doesn't exist");
            let external = MachineError::UndefinedState(to.clone());
            return self.fail_event(
                event_index,
                event_name,
                current_event,
                &from,
                &to,
                args,
                persisted,
                message,
                external,
            );
        }

        // old_state before_exit and exit
        {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from: &from,
                to: &to,
                args,
                phase: CallbackPhase::BeforeExit,
                persisted,
                error: None,
            };
            if let Err(error) = self.invoke_state_cb(&from, CallbackPhase::BeforeExit, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::Exit,
                ..event_ctx
            };
            if let Err(error) = self.invoke_state_cb(&from, CallbackPhase::Exit, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
        }

        // timestamps hook and global after_all_transitions, then transition after
        if self.definition.config.timestamps {
            let Self {
                definition,
                context,
                ..
            } = self;
            if let Some(callback) = definition.timestamp_callback.as_mut() {
                callback(context, &to);
            }
        }
        {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from: &from,
                to: &to,
                args,
                phase: CallbackPhase::AfterAllTransitions,
                persisted,
                error: None,
            };
            if let Err(error) = self.invoke_global(CallbackPhase::AfterAllTransitions, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::After,
                ..event_ctx
            };
            if let Err(error) = self.invoke_transition_cb(
                event_index,
                transition_index,
                CallbackPhase::After,
                &event_ctx,
            ) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
        }

        // new_state before_enter and enter
        {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from: &from,
                to: &to,
                args,
                phase: CallbackPhase::BeforeEnter,
                persisted,
                error: None,
            };
            if let Err(error) = self.invoke_state_cb(&to, CallbackPhase::BeforeEnter, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::Enter,
                ..event_ctx
            };
            if let Err(error) = self.invoke_state_cb(&to, CallbackPhase::Enter, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
        }

        if persisted {
            let save_result = {
                let Self {
                    persistence,
                    context,
                    ..
                } = self;
                match persistence.as_mut() {
                    Some(store) => store.save(
                        context,
                        &PersistenceContext {
                            event: event_name,
                            from: &from,
                            to: &to,
                        },
                    ),
                    None => Ok(true),
                }
            };
            match save_result {
                Err(message) => {
                    let external = MachineError::Persistence(message.clone());
                    return self.fail_event(
                        event_index,
                        event_name,
                        current_event,
                        &from,
                        &to,
                        args,
                        persisted,
                        message,
                        external,
                    );
                }
                Ok(false) => {
                    self.record_event_failed(event_name, &from);
                    self.invoke_ensure(
                        event_index,
                        event_name,
                        current_event,
                        &from,
                        &to,
                        args,
                        persisted,
                    )?;
                    return Ok(FireOutcome::PersistenceFailed { from, to });
                }
                Ok(true) => {
                    self.state = to.clone();
                    self.history.push(HistoryEntry {
                        event: event_name.to_string(),
                        from: from.clone(),
                        to: to.clone(),
                    });
                    let event_ctx = EventContext {
                        event: event_name,
                        current_event,
                        from: &from,
                        to: &to,
                        args,
                        phase: CallbackPhase::BeforeSuccess,
                        persisted,
                        error: None,
                    };
                    if let Err(error) =
                        self.invoke_event_cb(event_index, CallbackPhase::BeforeSuccess, &event_ctx)
                    {
                        return self.callback_failure(
                            event_index,
                            event_name,
                            current_event,
                            &from,
                            &to,
                            args,
                            persisted,
                            error,
                        );
                    }
                    let event_ctx = EventContext {
                        phase: CallbackPhase::Success,
                        ..event_ctx
                    };
                    if let Err(error) = self.invoke_transition_cb(
                        event_index,
                        transition_index,
                        CallbackPhase::Success,
                        &event_ctx,
                    ) {
                        return self.callback_failure(
                            event_index,
                            event_name,
                            current_event,
                            &from,
                            &to,
                            args,
                            persisted,
                            error,
                        );
                    }
                    if let Err(error) =
                        self.invoke_event_cb(event_index, CallbackPhase::Success, &event_ctx)
                    {
                        return self.callback_failure(
                            event_index,
                            event_name,
                            current_event,
                            &from,
                            &to,
                            args,
                            persisted,
                            error,
                        );
                    }
                }
            }
        } else {
            self.state = to.clone();
            self.history.push(HistoryEntry {
                event: event_name.to_string(),
                from: from.clone(),
                to: to.clone(),
            });
        }

        // old after_exit, new after_enter, event after, global after_all_events
        {
            let event_ctx = EventContext {
                event: event_name,
                current_event,
                from: &from,
                to: &to,
                args,
                phase: CallbackPhase::AfterExit,
                persisted,
                error: None,
            };
            if let Err(error) = self.invoke_state_cb(&from, CallbackPhase::AfterExit, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::AfterEnter,
                ..event_ctx
            };
            if let Err(error) = self.invoke_state_cb(&to, CallbackPhase::AfterEnter, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::After,
                ..event_ctx
            };
            if let Err(error) = self.invoke_event_cb(event_index, CallbackPhase::After, &event_ctx)
            {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
            let event_ctx = EventContext {
                phase: CallbackPhase::AfterAllEvents,
                ..event_ctx
            };
            if let Err(error) = self.invoke_global(CallbackPhase::AfterAllEvents, &event_ctx) {
                return self.callback_failure(
                    event_index,
                    event_name,
                    current_event,
                    &from,
                    &to,
                    args,
                    persisted,
                    error,
                );
            }
        }

        self.record_event_fired(event_name, &from, &to);
        self.invoke_ensure(
            event_index,
            event_name,
            current_event,
            &from,
            &to,
            args,
            persisted,
        )?;
        Ok(FireOutcome::Transitioned {
            from,
            to,
            persisted,
        })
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

    #[derive(Default)]
    struct Log {
        entries: std::cell::RefCell<Vec<String>>,
    }

    impl Log {
        fn push(&self, entry: impl Into<String>) {
            self.entries.borrow_mut().push(entry.into());
        }
    }

    #[derive(Default)]
    struct Store {
        saved: Option<&'static str>,
        fail: bool,
        error: bool,
        save_calls: usize,
        load_calls: usize,
    }

    impl Persistence<Log, &'static str> for Store {
        fn load(&mut self, context: &mut Log) -> Option<&'static str> {
            self.load_calls += 1;
            context.push("load");
            self.saved
        }

        fn save(
            &mut self,
            context: &mut Log,
            transition: &PersistenceContext<'_, &'static str>,
        ) -> Result<bool, String> {
            self.save_calls += 1;
            context.push(format!("persist:{}->{}", transition.from, transition.to));
            if self.error {
                Err("disk full".into())
            } else if self.fail {
                Ok(false)
            } else {
                self.saved = Some(*transition.to);
                Ok(true)
            }
        }
    }

    fn callback_machine() -> MachineBuilder<&'static str, Log> {
        MachineBuilder::<&'static str, Log>::new()
            .before_all_events(|ctx, _| {
                ctx.push("before_all_events");
                Ok(())
            })
            .after_all_events(|ctx, _| {
                ctx.push("after_all_events");
                Ok(())
            })
            .after_all_transitions(|ctx, _| {
                ctx.push("after_all_transitions");
                Ok(())
            })
            .error_on_all_events(|ctx, event| {
                ctx.push(format!("error_all:{}", event.error.unwrap_or_default()));
                Ok(())
            })
            .ensure_on_all_events(|ctx, _| {
                ctx.push("ensure_all_events");
                Ok(())
            })
            .before_all_transactions(|ctx, _| {
                ctx.push("before_all_transactions");
                Ok(())
            })
            .after_all_transactions(|ctx, _| {
                ctx.push("after_all_transactions");
                Ok(())
            })
            .after_all_commits(|ctx, _| {
                ctx.push("after_all_commits");
                Ok(())
            })
            .state_with("open", |state| {
                state
                    .initial(true)
                    .before_enter(|ctx, _| {
                        ctx.push("before_enter_open");
                        Ok(())
                    })
                    .enter(|ctx, _| {
                        ctx.push("enter_open");
                        Ok(())
                    })
                    .after_enter(|ctx, _| {
                        ctx.push("after_enter_open");
                        Ok(())
                    })
                    .before_exit(|ctx, _| {
                        ctx.push("before_exit_open");
                        Ok(())
                    })
                    .exit(|ctx, _| {
                        ctx.push("exit_open");
                        Ok(())
                    })
                    .after_exit(|ctx, _| {
                        ctx.push("after_exit_open");
                        Ok(())
                    })
            })
            .state_with("closed", |state| {
                state
                    .before_enter(|ctx, _| {
                        ctx.push("before_enter_closed");
                        Ok(())
                    })
                    .enter(|ctx, _| {
                        ctx.push("enter_closed");
                        Ok(())
                    })
                    .after_enter(|ctx, _| {
                        ctx.push("after_enter_closed");
                        Ok(())
                    })
                    .before_exit(|ctx, _| {
                        ctx.push("before_exit_closed");
                        Ok(())
                    })
                    .exit(|ctx, _| {
                        ctx.push("exit_closed");
                        Ok(())
                    })
                    .after_exit(|ctx, _| {
                        ctx.push("after_exit_closed");
                        Ok(())
                    })
            })
            .event_with("close", |event| {
                event
                    .before(|ctx, _| {
                        ctx.push("before_event");
                        Ok(())
                    })
                    .guard_named("event_guard", |ctx, _| {
                        ctx.push("event_guard");
                        true
                    })
                    .before_transaction(|ctx, _| {
                        ctx.push("before_transaction_event");
                        Ok(())
                    })
                    .before_success(|ctx, _| {
                        ctx.push("before_success_event");
                        Ok(())
                    })
                    .success(|ctx, _| {
                        ctx.push("success_event");
                        Ok(())
                    })
                    .error(|ctx, event| {
                        ctx.push(format!("error_event:{}", event.error.unwrap_or_default()));
                        Ok(())
                    })
                    .after_commit(|ctx, _| {
                        ctx.push("after_commit_event");
                        Ok(())
                    })
                    .after_transaction(|ctx, _| {
                        ctx.push("after_transaction_event");
                        Ok(())
                    })
                    .ensure(|ctx, _| {
                        ctx.push("ensure_event");
                        Ok(())
                    })
                    .after(|ctx, _| {
                        ctx.push("after_event");
                        Ok(())
                    })
                    .transition_with(["open"], ["closed"], |transition| {
                        transition
                            .guard_named("transition_guard", |ctx, _| {
                                ctx.push("transition_guard");
                                true
                            })
                            .after(|ctx, _| {
                                ctx.push("after_transition");
                                Ok(())
                            })
                            .success(|ctx, _| {
                                ctx.push("transition_success");
                                Ok(())
                            })
                    })
            })
            .event_with("reopen", |event| event.transition("closed", "open"))
    }

    #[test]
    fn full_callback_order_matches_aasm_lifecycle() {
        let mut machine = Fsm::new(callback_machine().build(), Log::default()).unwrap();
        machine.set_persistence(Store::default());
        let outcome = machine.fire_persisted("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::Transitioned {
                from: "open",
                to: "closed",
                persisted: true,
            }
        );
        assert_eq!(machine.state(), &"closed");
        assert_eq!(machine.current_event(), Some("close!"));
        assert_eq!(machine.from_state(), Some(&"open"));
        assert_eq!(machine.to_state(), Some(&"closed"));
        assert_eq!(machine.history().len(), 1);
        assert_eq!(machine.history()[0].event, "close");
        assert_eq!(
            *machine.context().entries.borrow(),
            vec![
                "before_transaction_event",
                "before_all_transactions",
                "before_all_events",
                "before_event",
                "event_guard",
                "transition_guard",
                "before_exit_open",
                "exit_open",
                "after_all_transitions",
                "after_transition",
                "before_enter_closed",
                "enter_closed",
                "persist:open->closed",
                "before_success_event",
                "transition_success",
                "success_event",
                "after_exit_open",
                "after_enter_closed",
                "after_event",
                "after_all_events",
                "ensure_event",
                "ensure_all_events",
                "after_commit_event",
                "after_all_commits",
                "after_transaction_event",
                "after_all_transactions",
            ]
        );
    }

    #[test]
    fn non_persisted_fire_skips_success_and_transaction_callbacks() {
        let mut machine = Fsm::new(callback_machine().build(), Log::default()).unwrap();
        let outcome = machine.fire("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::Transitioned {
                from: "open",
                to: "closed",
                persisted: false,
            }
        );
        let entries = machine.context().entries.borrow();
        assert!(!entries.iter().any(|entry| entry.starts_with("persist:")));
        assert!(!entries.iter().any(|entry| entry == "before_success_event"));
        assert!(!entries.iter().any(|entry| entry == "transition_success"));
        assert!(!entries.iter().any(|entry| entry == "success_event"));
        assert!(!entries
            .iter()
            .any(|entry| entry == "before_all_transactions"));
        assert!(!entries.iter().any(|entry| entry == "after_commit_event"));
        assert_eq!(machine.current_event(), Some("close"));
    }

    #[test]
    fn event_guard_failure_records_labels_and_runs_only_ensure_callbacks() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state("closed")
            .before_all_events(|ctx, _| {
                ctx.push("before_all_events");
                Ok(())
            })
            .ensure_on_all_events(|ctx, _| {
                ctx.push("ensure_all_events");
                Ok(())
            })
            .state_with("open", |state| {
                state.before_exit(|ctx, _| {
                    ctx.push("before_exit_open");
                    Ok(())
                })
            })
            .event_with("close", |event| {
                event
                    .before(|ctx, _| {
                        ctx.push("before_event");
                        Ok(())
                    })
                    .guard_named("event_guard", |_, _| false)
                    .ensure(|ctx, _| {
                        ctx.push("ensure_event");
                        Ok(())
                    })
                    .error(|ctx, _| {
                        ctx.push("error_event");
                        Ok(())
                    })
                    .after(|ctx, _| {
                        ctx.push("after_event");
                        Ok(())
                    })
                    .transition_with(["open"], ["closed"], |transition| {
                        transition.guard_named("transition_guard", |_, _| true)
                    })
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let error = machine.fire("close", &[]).unwrap_err();
        assert!(matches!(error, MachineError::InvalidTransition { .. }));
        assert_eq!(
            error.to_string(),
            "Event 'close' cannot transition from 'open'. Failed callback(s): [\"event_guard\"]."
        );
        assert_eq!(machine.state(), &"open");
        assert_eq!(machine.last_failures(), &["event_guard".to_string()]);
        assert_eq!(
            *machine.context().entries.borrow(),
            vec![
                "before_all_events",
                "before_event",
                "ensure_event",
                "ensure_all_events"
            ]
        );
    }

    #[test]
    fn multiple_transitions_try_until_a_guard_passes() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("draft")
            .state("blocked")
            .state("published")
            .event_with("publish", |event| {
                event
                    .transition_with(["draft"], ["blocked"], |transition| {
                        transition
                            .guard_named("first", |_, _| false)
                            .after(|ctx, _| {
                                ctx.push("first");
                                Ok(())
                            })
                    })
                    .transition_with(["draft"], ["published"], |transition| {
                        transition
                            .guard_named("second", |_, _| true)
                            .after(|ctx, _| {
                                ctx.push("second");
                                Ok(())
                            })
                    })
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        assert!(machine.may_fire("publish", &[]));
        let outcome = machine.fire("publish", &[]).unwrap();
        assert!(matches!(
            outcome,
            FireOutcome::Transitioned {
                to: "published",
                ..
            }
        ));
        assert_eq!(*machine.context().entries.borrow(), vec!["second"]);
        assert_eq!(machine.last_failures(), &["first".to_string()]);
    }

    #[test]
    fn guards_unless_targets_and_args_work_together() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("sleeping")
            .state("showering")
            .state("working")
            .event_with("wakeup", |event| {
                event
                    .guard_named("polite", |_, ev| {
                        ev.args.first().and_then(Arg::as_str) == Some("please")
                    })
                    .transition_with(["sleeping"], ["showering", "working"], |transition| {
                        transition
                            .unless_named("never_block", |_, _| false)
                            .after(|ctx, ev| {
                                ctx.push(format!(
                                    "{}:{}:{}:{}",
                                    ev.phase as u8,
                                    ev.from,
                                    ev.to,
                                    ev.args.len()
                                ));
                                Ok(())
                            })
                    })
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        assert!(!machine.may_fire("wakeup", &[]));
        assert!(machine.may_fire("wakeup", &[Arg::Symbol("please".into())]));
        let args = [Arg::Symbol("please".into()), Arg::Int(7)];
        assert!(!machine.may_fire_to("wakeup", Some(&"nope"), &args));
        let outcome = machine.fire_to("wakeup", Some(&"working"), &args).unwrap();
        assert!(matches!(
            outcome,
            FireOutcome::Transitioned { to: "working", .. }
        ));
        let default = {
            let mut m = Fsm::new(
                {
                    let mut b: MachineBuilder<&'static str, ()> =
                        MachineBuilder::<&'static str, ()>::new()
                            .state("a")
                            .state("b")
                            .state("c");
                    b = b.event_with("go", |event| event.transition_from(["a"], ["b", "c"]));
                    b.build()
                },
                (),
            )
            .unwrap();
            default_state(&mut m);
            *m.state()
        };
        assert_eq!(default, "b");
        assert_eq!(machine.context().entries.borrow().len(), 1);
    }

    fn default_state(machine: &mut Fsm<&'static str, ()>) {
        machine.fire("go", &[]).unwrap();
    }

    #[test]
    fn callback_errors_run_error_and_ensure_callbacks() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state_with("closed", |state| {
                state.before_enter(|_, _| Err(CallbackError::message("boom")))
            })
            .event_with("close", |event| {
                event
                    .error(|ctx, ev| {
                        ctx.push(format!(
                            "error:{}:{}:{}",
                            ev.error.unwrap_or_default(),
                            ev.from,
                            ev.to
                        ));
                        Ok(())
                    })
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let outcome = machine.fire("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::ErrorHandled {
                message: "boom".into()
            }
        );
        assert_eq!(machine.state(), &"open");
        assert_eq!(
            *machine.context().entries.borrow(),
            vec!["error:boom:open:closed", "ensure"]
        );

        // No error callback: return the callback error, but still run ensure.
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state_with("closed", |state| {
                state.before_enter(|_, _| Err(CallbackError::message("boom")))
            })
            .event_with("close", |event| {
                event
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let error = machine.fire("close", &[]).unwrap_err();
        assert_eq!(
            error,
            MachineError::Callback {
                event: "close".into(),
                message: "boom".into()
            }
        );
        assert_eq!(*machine.context().entries.borrow(), vec!["ensure"]);

        // A failing error callback overrides the original error.
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state_with("closed", |state| {
                state.before_enter(|_, _| Err(CallbackError::message("boom")))
            })
            .event_with("close", |event| {
                event
                    .error(|_, _| Err(CallbackError::message("handler broke")))
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let error = machine.fire("close", &[]).unwrap_err();
        assert_eq!(
            error,
            MachineError::Callback {
                event: "close".into(),
                message: "handler broke".into()
            }
        );
        assert_eq!(*machine.context().entries.borrow(), vec!["ensure"]);

        // Global error_on_all_events handles when no event error callback handled it.
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .error_on_all_events(|ctx, ev| {
                ctx.push(format!("global:{}", ev.error.unwrap_or_default()));
                Ok(())
            })
            .state("open")
            .state_with("closed", |state| {
                state.before_enter(|_, _| Err(CallbackError::message("boom")))
            })
            .event("close")
            .event_with("close", |event| event.transition("open", "closed"));
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        assert_eq!(
            machine.fire("close", &[]).unwrap(),
            FireOutcome::ErrorHandled {
                message: "boom".into()
            }
        );
        assert_eq!(*machine.context().entries.borrow(), vec!["global:boom"]);
    }

    #[test]
    fn post_transition_callback_error_leaves_new_state_and_can_be_handled() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state("closed")
            .event_with("close", |event| {
                event
                    .after(|_, _| Err(CallbackError::message("after failed")))
                    .error(|ctx, _| {
                        ctx.push("handled");
                        Ok(())
                    })
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let outcome = machine.fire("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::ErrorHandled {
                message: "after failed".into()
            }
        );
        assert_eq!(machine.state(), &"closed");
        assert_eq!(machine.history().len(), 1);
        assert_eq!(
            *machine.context().entries.borrow(),
            vec!["handled", "ensure"]
        );
    }

    #[test]
    fn halt_stops_only_the_remaining_callbacks_in_that_phase() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state_with("open", |state| {
                state
                    .initial(true)
                    .exit(|ctx, _| {
                        ctx.push("one");
                        Ok(())
                    })
                    .exit(|_, _| Err(CallbackError::Halt))
                    .exit(|ctx, _| {
                        ctx.push("three");
                        Ok(())
                    })
            })
            .state_with("closed", |state| {
                state.before_enter(|ctx, _| {
                    ctx.push("enter_closed");
                    Ok(())
                })
            })
            .event_with("close", |event| {
                event
                    .error(|ctx, _| {
                        ctx.push("error");
                        Ok(())
                    })
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        let outcome = machine.fire("close", &[]).unwrap();
        assert!(matches!(outcome, FireOutcome::Transitioned { .. }));
        assert_eq!(machine.state(), &"closed");
        assert_eq!(
            *machine.context().entries.borrow(),
            vec!["one", "enter_closed", "ensure"]
        );
    }

    #[test]
    fn persistence_loads_saves_rolls_back_and_reports_errors() {
        let builder = || {
            let mut builder: MachineBuilder<&'static str, Log> =
                MachineBuilder::<&'static str, Log>::new()
                    .before_all_transactions(|ctx, _| {
                        ctx.push("before_all_tx");
                        Ok(())
                    })
                    .after_all_transactions(|ctx, _| {
                        ctx.push("after_all_tx");
                        Ok(())
                    })
                    .after_all_commits(|ctx, _| {
                        ctx.push("after_all_commits");
                        Ok(())
                    })
                    .before_all_events(|ctx, _| {
                        ctx.push("before_all_events");
                        Ok(())
                    })
                    .after_all_events(|ctx, _| {
                        ctx.push("after_all_events");
                        Ok(())
                    })
                    .ensure_on_all_events(|ctx, _| {
                        ctx.push("ensure_all_events");
                        Ok(())
                    })
                    .on_event_fired(|ctx, event, from, to| {
                        ctx.push(format!("fired:{event}:{from}:{to}"));
                    })
                    .on_event_failed(|ctx, event, from| {
                        ctx.push(format!("failed:{event}:{from}"));
                    })
                    .state_with("open", |state| {
                        state
                            .initial(true)
                            .before_exit(|ctx, _| {
                                ctx.push("before_exit_open");
                                Ok(())
                            })
                            .exit(|ctx, _| {
                                ctx.push("exit_open");
                                Ok(())
                            })
                            .after_exit(|ctx, _| {
                                ctx.push("after_exit_open");
                                Ok(())
                            })
                    })
                    .state_with("closed", |state| {
                        state
                            .before_enter(|ctx, _| {
                                ctx.push("before_enter_closed");
                                Ok(())
                            })
                            .after_enter(|ctx, _| {
                                ctx.push("after_enter_closed");
                                Ok(())
                            })
                    });
            builder = builder.event_with("close", |event| {
                event
                    .before_transaction(|ctx, _| {
                        ctx.push("before_tx_event");
                        Ok(())
                    })
                    .after_transaction(|ctx, _| {
                        ctx.push("after_tx_event");
                        Ok(())
                    })
                    .after_commit(|ctx, _| {
                        ctx.push("after_commit_event");
                        Ok(())
                    })
                    .before(|ctx, _| {
                        ctx.push("before_event");
                        Ok(())
                    })
                    .before_success(|ctx, _| {
                        ctx.push("before_success_event");
                        Ok(())
                    })
                    .success(|ctx, _| {
                        ctx.push("success_event");
                        Ok(())
                    })
                    .after(|ctx, _| {
                        ctx.push("after_event");
                        Ok(())
                    })
                    .ensure(|ctx, _| {
                        ctx.push("ensure_event");
                        Ok(())
                    })
                    .error(|ctx, ev| {
                        ctx.push(format!("error_event:{}", ev.error.unwrap_or_default()));
                        Ok(())
                    })
                    .transition_with(["open"], ["closed"], |transition| {
                        transition
                            .after(|ctx, _| {
                                ctx.push("after_transition");
                                Ok(())
                            })
                            .success(|ctx, _| {
                                ctx.push("success_transition");
                                Ok(())
                            })
                    })
            });
            builder
        };

        let mut machine = Fsm::new(builder().build(), Log::default()).unwrap();
        machine.set_persistence(Store {
            saved: Some("closed"),
            ..Store::default()
        });
        assert!(machine.load_persisted_state().unwrap());
        assert_eq!(machine.state(), &"closed");
        assert_eq!(*machine.context().entries.borrow(), vec!["load"]);

        let mut machine = Fsm::new(builder().build(), Log::default()).unwrap();
        machine.set_persistence(Store::default());
        assert!(!machine.load_persisted_state().unwrap());
        let outcome = machine.fire_persisted("close", &[]).unwrap();
        assert!(matches!(
            outcome,
            FireOutcome::Transitioned {
                from: "open",
                to: "closed",
                persisted: true
            }
        ));
        assert_eq!(
            *machine.context().entries.borrow(),
            vec![
                "load",
                "before_tx_event",
                "before_all_tx",
                "before_all_events",
                "before_event",
                "before_exit_open",
                "exit_open",
                "after_transition",
                "before_enter_closed",
                "persist:open->closed",
                "before_success_event",
                "success_transition",
                "success_event",
                "after_exit_open",
                "after_enter_closed",
                "after_event",
                "after_all_events",
                "fired:close:open:closed",
                "ensure_event",
                "ensure_all_events",
                "after_commit_event",
                "after_all_commits",
                "after_tx_event",
                "after_all_tx",
            ]
        );

        // A rejected save rolls back and skips success and after callbacks.
        let mut machine = Fsm::new(builder().build(), Log::default()).unwrap();
        machine.set_persistence(Store {
            fail: true,
            ..Store::default()
        });
        machine.context_mut().entries.borrow_mut().clear();
        let outcome = machine.fire_persisted("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::PersistenceFailed {
                from: "open",
                to: "closed"
            }
        );
        assert_eq!(machine.state(), &"open");
        assert!(machine.history().is_empty());
        let entries = machine.context().entries.borrow();
        for skipped in [
            "before_success_event",
            "success_transition",
            "success_event",
            "after_exit_open",
            "after_enter_closed",
            "after_event",
            "after_all_events",
            "after_commit_event",
            "fired:close:open:closed",
        ] {
            assert!(!entries.iter().any(|entry| entry == skipped), "{skipped}");
        }
        assert!(entries.iter().any(|entry| entry == "failed:close:open"));
        assert_eq!(entries.last().unwrap(), "after_all_tx");

        // A save error goes through error and ensure callbacks.
        let mut machine = Fsm::new(builder().build(), Log::default()).unwrap();
        machine.set_persistence(Store {
            error: true,
            ..Store::default()
        });
        machine.context_mut().entries.borrow_mut().clear();
        let outcome = machine.fire_persisted("close", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::ErrorHandled {
                message: "disk full".into()
            }
        );
        assert_eq!(machine.state(), &"open");
        assert!(machine
            .context()
            .entries
            .borrow()
            .contains(&"error_event:disk full".to_string()));
        assert!(!machine
            .context()
            .entries
            .borrow()
            .iter()
            .any(|entry| entry == "after_commit_event"));
        assert_eq!(
            *machine.context().entries.borrow().last().unwrap(),
            "after_all_tx"
        );

        // Without an error callback the persistence error is returned.
        let plain: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("open")
            .state("closed")
            .after_all_transactions(|ctx, _| {
                ctx.push("after_all_tx");
                Ok(())
            })
            .event_with("close", |event| {
                event
                    .ensure(|ctx, _| {
                        ctx.push("ensure");
                        Ok(())
                    })
                    .transition("open", "closed")
            });
        let mut machine = Fsm::new(plain.build(), Log::default()).unwrap();
        machine.set_persistence(Store {
            error: true,
            ..Store::default()
        });
        let error = machine.fire_persisted("close", &[]).unwrap_err();
        assert_eq!(error, MachineError::Persistence("disk full".into()));
        assert_eq!(machine.state(), &"open");
        assert_eq!(
            *machine.context().entries.borrow(),
            vec!["persist:open->closed", "ensure", "after_all_tx"]
        );
    }

    #[test]
    fn inspection_matches_aasm_queries() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .machine_name("left")
            .namespace(Namespace::MachineName)
            .state_with("open", |state| state.initial(true).display("Opened"))
            .state("closed")
            .state("final")
            .event_with("close", |event| event.transition("open", "closed"))
            .event_with("null", |event| {
                event
                    .guard_named("denied", |_, _| false)
                    .transition("open", "final")
            });
        let machine = Fsm::new(builder.build(), Log::default()).unwrap();
        assert_eq!(machine.state(), &"open");
        assert!(machine.is(&"open"));
        assert_eq!(machine.human_state(), "Opened");
        assert_eq!(machine.display_name_for_state(&"closed"), Some("Closed"));
        assert_eq!(
            machine.states_for_select(),
            vec![
                ("Opened".to_string(), "open".to_string()),
                ("Closed".to_string(), "closed".to_string()),
                ("Final".to_string(), "final".to_string()),
            ]
        );
        assert_eq!(machine.states().len(), 3);
        assert_eq!(machine.states()[0], "open");
        assert_eq!(machine.events()[0].name(), "close");
        assert_eq!(machine.events()[1].name(), "null");
        assert_eq!(machine.events_from_current(), vec!["close", "null"]);
        assert_eq!(machine.permitted_events(&[]), vec!["close"]);
        assert_eq!(machine.allowed_events(&[]), vec!["close"]);
        assert_eq!(machine.non_permitted_events(&[]), vec!["null"]);
        assert_eq!(
            machine.permitted_transitions(&[]),
            vec![PermittedTransition {
                event: "close".into(),
                state: "closed",
            }]
        );
        assert_eq!(
            machine
                .permitted_states(&[])
                .iter()
                .map(|state| state.name)
                .collect::<Vec<_>>(),
            vec!["closed"]
        );
        assert_eq!(
            machine
                .non_permitted_states(&[])
                .iter()
                .map(|state| state.name)
                .collect::<Vec<_>>(),
            vec!["final"]
        );
        assert_eq!(machine.from_states_for_state(&"closed", None), vec!["open"]);
        assert_eq!(
            machine.from_states_for_state(&"closed", Some("close")),
            vec!["open"]
        );
        assert_eq!(
            machine.from_states_for_state(&"closed", Some("null")),
            Vec::<&str>::new()
        );

        let close = machine.event_def("close").unwrap();
        assert_eq!(close.transitions().len(), 1);
        assert_eq!(close.transitions_from_state(&"open").len(), 1);
        assert!(close.has_transitions_from_state(&"open"));
        assert!(!close.has_transitions_from_state(&"closed"));
        assert!(close.has_transitions_to_state(&"closed"));
        assert_eq!(
            close.transitions_to_state(&"closed")[0].from(),
            Some(&"open")
        );
        assert_eq!(
            close.transitions_to_state(&"closed")[0].targets(),
            &["closed"]
        );
        assert!(!close.transitions()[0].has_guard());
        assert!(machine.event_def("null").unwrap().has_event_guard());
        assert!(!machine.event_def("null").unwrap().transitions()[0].has_guard());
        assert!(machine
            .events_from_state(&"open", Some(true), &["close".to_string()], &[])
            .is_empty());

        assert_eq!(
            machine.definition().event_method_name("close"),
            "close_left"
        );
        assert_eq!(
            machine.definition().state_method_name(&"open"),
            "left_open?"
        );
        assert_eq!(
            machine.definition().state_constant_name(&"open"),
            "STATE_LEFT_OPEN"
        );
        assert_eq!(machine.definition().column(), "left");

        let named: MachineBuilder<&'static str, ()> = MachineBuilder::<&'static str, ()>::new()
            .machine_name("review")
            .namespace_named("review")
            .state("approved")
            .event_with("approve", |event| event.transition("approved", "approved"));
        let named = named.build();
        assert_eq!(named.event_method_name("approve"), "approve_review");
        assert_eq!(named.state_method_name(&"approved"), "review_approved?");
        assert_eq!(
            named.state_constant_name(&"approved"),
            "STATE_REVIEW_APPROVED"
        );
        assert_eq!(named.column(), "review");

        let explicit_column = MachineBuilder::<&'static str, ()>::new()
            .column("status")
            .state("open")
            .build();
        assert_eq!(explicit_column.column(), "status");
        let default_column = MachineBuilder::<&'static str, ()>::new()
            .state("open")
            .build();
        assert_eq!(default_column.column(), "aasm_state");

        // Non-whiny fires report NotAllowed and keep failure labels.
        let quiet: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .whiny(false)
            .state("open")
            .state("closed")
            .event_with("null", |event| {
                event
                    .guard_named("denied", |_, _| false)
                    .transition("open", "closed")
            });
        let mut quiet = Fsm::new(quiet.build(), Log::default()).unwrap();
        let outcome = quiet.fire("null", &[]).unwrap();
        assert_eq!(
            outcome,
            FireOutcome::NotAllowed {
                from: "open",
                event: "null".into(),
                failures: vec!["denied".into()],
            }
        );

        // Direct assignment can be forbidden or validated.
        let guarded: MachineBuilder<&'static str, ()> = MachineBuilder::<&'static str, ()>::new()
            .no_direct_assignment(true)
            .state("open")
            .state("closed");
        let mut guarded = Fsm::new(guarded.build(), ()).unwrap();
        assert_eq!(
            guarded.set_state_direct("closed"),
            Err(MachineError::NoDirectAssignment)
        );
        let plain: MachineBuilder<&'static str, ()> = MachineBuilder::<&'static str, ()>::new()
            .state("open")
            .state("closed");
        let mut plain = Fsm::new(plain.build(), ()).unwrap();
        plain.set_state_direct("closed").unwrap();
        assert_eq!(plain.state(), &"closed");
        assert_eq!(
            plain.set_state_direct("missing"),
            Err(MachineError::UndefinedState("missing"))
        );

        // Redefining an event replaces it in place.
        let replaced = MachineBuilder::<&'static str, ()>::new()
            .state("a")
            .state("b")
            .state("c")
            .event_with("go", |event| event.transition("a", "b"))
            .event_with("go", |event| event.transition("a", "c"))
            .build();
        let mut replaced = Fsm::new(replaced, ()).unwrap();
        assert_eq!(replaced.events().len(), 1);
        assert_eq!(
            replaced.fire("go", &[]).unwrap(),
            FireOutcome::Transitioned {
                from: "a",
                to: "c",
                persisted: false,
            }
        );
    }

    #[test]
    fn initial_state_selection_and_entry_callbacks_match_aasm() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("pending")
            .state_with("in_progress", |state| {
                state
                    .display("Working")
                    .before_enter(|ctx, ev| {
                        ctx.push(format!("before:{}:{}:{}", ev.from, ev.to, ev.event));
                        Ok(())
                    })
                    .enter(|ctx, _| {
                        ctx.push("enter");
                        Ok(())
                    })
                    .after_enter(|ctx, _| {
                        ctx.push("after");
                        Ok(())
                    })
            });
        let definition = builder.build();
        assert_eq!(definition.initial_state(), Some(&"pending"));
        let existing = definition.state(&"in_progress").unwrap();
        assert_eq!(existing.display_name(), "Working");
        assert_eq!(
            existing.for_select(),
            ("Working".into(), "in_progress".into())
        );

        let dynamic: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("rich")
            .state("poor")
            .initial_state_with(|ctx: &Log| {
                if ctx.entries.borrow().is_empty() {
                    "poor"
                } else {
                    "rich"
                }
            });
        let dynamic = dynamic.build();
        assert!(dynamic.has_dynamic_initial_state());
        let mut dynamic = Fsm::new(dynamic, Log::default()).unwrap();
        assert_eq!(dynamic.state(), &"poor");
        dynamic.context_mut().push("rich now");
        dynamic.enter_initial_state().unwrap();
        assert_eq!(dynamic.state(), &"rich");

        let explicit: MachineBuilder<&'static str, Log> =
            MachineBuilder::<&'static str, Log>::new()
                .state("pending")
                .state_with("in_progress", |state| {
                    state
                        .initial(true)
                        .before_enter(|ctx, ev| {
                            ctx.push(format!("before:{}:{}:{}", ev.from, ev.to, ev.event));
                            Ok(())
                        })
                        .enter(|ctx, _| {
                            ctx.push("enter");
                            Ok(())
                        })
                        .after_enter(|ctx, _| {
                            ctx.push("after");
                            Ok(())
                        })
                })
                .initial_state("in_progress");
        let mut machine = Fsm::new(explicit.build(), Log::default()).unwrap();
        assert_eq!(machine.state(), &"in_progress");
        machine.enter_initial_state().unwrap();
        assert_eq!(machine.state(), &"in_progress");
        assert_eq!(
            *machine.context().entries.borrow(),
            vec!["before:in_progress:in_progress:", "after"]
        );

        let default_human = MachineBuilder::<&'static str, ()>::new()
            .state("in_progress")
            .build();
        assert_eq!(default_human.states()[0].display_name(), "In progress");

        let failing: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .state("a")
            .state_with("b", |state| {
                state
                    .initial(true)
                    .before_enter(|_, _| Err(CallbackError::message("no")))
            });
        let definition = failing.build();
        let mut machine = Fsm::with_state(definition, Log::default(), "a").unwrap();
        assert_eq!(
            machine.enter_initial_state(),
            Err(MachineError::Callback {
                event: String::new(),
                message: "no".into()
            })
        );
        assert_eq!(machine.state(), &"a");
    }

    #[test]
    fn timestamps_and_event_hooks_follow_the_lifecycle() {
        let builder: MachineBuilder<&'static str, Log> = MachineBuilder::<&'static str, Log>::new()
            .timestamps(true)
            .on_timestamp(|ctx, state| ctx.push(format!("ts:{state}")))
            .after_all_transitions(|ctx, _| {
                ctx.push("after_all_transitions");
                Ok(())
            })
            .state_with("open", |state| state.initial(true))
            .state_with("closed", |state| {
                state.enter(|ctx, _| {
                    ctx.push("enter_closed");
                    Ok(())
                })
            })
            .on_event_fired(|ctx, event, from, to| {
                ctx.push(format!("fired:{event}:{from}:{to}"));
            })
            .on_event_failed(|ctx, event, from| {
                ctx.push(format!("failed:{event}:{from}"));
            })
            .event_with("go", |event| event.transition("open", "closed"));
        let mut machine = Fsm::new(builder.build(), Log::default()).unwrap();
        machine.fire_persisted("go", &[]).unwrap();
        assert_eq!(
            *machine.context().entries.borrow(),
            vec![
                "ts:closed",
                "after_all_transitions",
                "enter_closed",
                "fired:go:open:closed"
            ]
        );
        let error = machine.fire("go", &[]).unwrap_err();
        assert!(matches!(error, MachineError::InvalidTransition { .. }));
        assert_eq!(
            machine.context().entries.borrow().last().unwrap(),
            "failed:go:closed"
        );
    }

    #[test]
    fn invalid_states_events_and_empty_machines_are_reported() {
        let empty = MachineBuilder::<&'static str, ()>::new().build();
        assert_eq!(Fsm::new(empty, ()).unwrap_err(), MachineError::NoStates);

        let missing_initial = MachineBuilder::<&'static str, ()>::new()
            .state("a")
            .initial_state("ghost")
            .build();
        assert_eq!(
            Fsm::new(missing_initial, ()).unwrap_err(),
            MachineError::UndefinedState("ghost")
        );

        let missing_target: MachineBuilder<&'static str, Log> =
            MachineBuilder::<&'static str, Log>::new()
                .state("a")
                .event_with("go", |event| {
                    event
                        .ensure(|ctx, _| {
                            ctx.push("ensure");
                            Ok(())
                        })
                        .transition("a", "ghost")
                });
        let mut machine = Fsm::new(missing_target.build(), Log::default()).unwrap();
        assert_eq!(
            machine.fire("go", &[]),
            Err(MachineError::UndefinedState("ghost"))
        );
        assert_eq!(machine.state(), &"a");
        assert_eq!(*machine.context().entries.borrow(), vec!["ensure"]);

        let mut machine = Fsm::new(callback_machine().build(), Log::default()).unwrap();
        assert_eq!(
            machine.fire("missing", &[]),
            Err(MachineError::UnknownEvent("missing".into()))
        );
        assert_eq!(
            machine.fire_persisted("missing", &[]),
            Err(MachineError::UnknownEvent("missing!".into()))
        );
        assert_eq!(machine.current_event(), None);
        assert!(!machine.may_fire("missing", &[]));
    }

    #[test]
    fn legacy_machine_skips_rules_whose_guard_fails() {
        let mut machine = StateMachine::new("draft")
            .with_guarded_transition("publish", &["draft"], "blocked", |_| false)
            .with_guarded_transition("publish", &["draft"], "published", |_| true);
        assert!(machine.can_fire("publish"));
        assert_eq!(machine.fire("publish").unwrap(), &"published");

        let mut blocked = StateMachine::new("draft").with_guarded_transition(
            "publish",
            &["draft"],
            "blocked",
            |_| false,
        );
        assert_eq!(
            blocked.fire("publish").unwrap_err(),
            AasmError::GuardFailed {
                from: "draft",
                event: "publish".into()
            }
        );
    }
}
