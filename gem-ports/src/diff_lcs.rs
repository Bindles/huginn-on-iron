//! A pure-Rust port of the diff-lcs gem.
//!
//! The legacy [`Change`] enum and [`diff`] function keep their original
//! behaviour. The rest of the module follows the Ruby gem closely:
//! [`lcs`], [`diff_hunks`], [`sdiff`], sequence/balanced traversal callbacks,
//! patch application in either direction with auto-discovery,
//! [`ContextChange`], and [`Hunk`] rendering in old, unified and context
//! formats.

use std::collections::HashMap;
use std::fmt;

mod hunk;
#[cfg(test)]
mod tests;

pub use hunk::{context_diff, format_diff, old_diff, unified_diff, DiffFormat, Hunk};

/// One element-level change between two sequences.
///
/// `Delete` and `Equal` carry `old_index`; `Insert` and `Equal` carry
/// `new_index`. This is the original focused API and is kept for
/// compatibility. Ruby-compatible hunks use the same variants with only
/// `Delete` and `Insert` entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change<T> {
    Equal {
        old_index: usize,
        new_index: usize,
        value: T,
    },
    Delete {
        old_index: usize,
        value: T,
    },
    Insert {
        new_index: usize,
        value: T,
    },
}

impl<T> Change<T> {
    /// The Ruby action character (`=`, `-`, `+`).
    pub fn action(&self) -> char {
        match self {
            Change::Equal { .. } => '=',
            Change::Delete { .. } => '-',
            Change::Insert { .. } => '+',
        }
    }

    /// Whether this change adds an element.
    pub fn adding(&self) -> bool {
        matches!(self, Change::Insert { .. })
    }

    /// Whether this change removes an element.
    pub fn deleting(&self) -> bool {
        matches!(self, Change::Delete { .. })
    }

    /// Whether this change makes no edit.
    pub fn unchanged(&self) -> bool {
        matches!(self, Change::Equal { .. })
    }

    /// The old or new position, depending on the change kind.
    pub fn position(&self) -> usize {
        match self {
            Change::Equal { old_index, .. } | Change::Delete { old_index, .. } => *old_index,
            Change::Insert { new_index, .. } => *new_index,
        }
    }

    /// Access the element carried by the change.
    pub fn element(&self) -> &T {
        match self {
            Change::Equal { value, .. }
            | Change::Delete { value, .. }
            | Change::Insert { value, .. } => value,
        }
    }

    /// Consume the change and return its element.
    pub fn into_element(self) -> T {
        match self {
            Change::Equal { value, .. }
            | Change::Delete { value, .. }
            | Change::Insert { value, .. } => value,
        }
    }
}

/// A contextual change, equivalent to `Diff::LCS::ContextChange`.
///
/// Actions are `=`, `-`, `+`, `!`, `<` and `>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextChange<T> {
    pub action: char,
    pub old_position: Option<usize>,
    pub old_element: Option<T>,
    pub new_position: Option<usize>,
    pub new_element: Option<T>,
}

impl<T> ContextChange<T> {
    /// Construct a context change from all five Ruby fields.
    pub fn new(
        action: char,
        old_position: Option<usize>,
        old_element: Option<T>,
        new_position: Option<usize>,
        new_element: Option<T>,
    ) -> Result<Self, PatchError> {
        if !is_valid_action(action) {
            return Err(PatchError::InvalidAction(action));
        }
        Ok(Self {
            action,
            old_position,
            old_element,
            new_position,
            new_element,
        })
    }

    pub fn adding(&self) -> bool {
        self.action == '+'
    }

    pub fn deleting(&self) -> bool {
        self.action == '-'
    }

    pub fn unchanged(&self) -> bool {
        self.action == '='
    }

    pub fn changed(&self) -> bool {
        self.action == '!'
    }

    pub fn finished_a(&self) -> bool {
        self.action == '>'
    }

    pub fn finished_b(&self) -> bool {
        self.action == '<'
    }

    /// Convert `<` to `-` and `>` to `+` and clear the unused side.
    pub fn simplify(self) -> Self {
        match self.action {
            '-' | '<' => Self {
                action: '-',
                old_position: self.old_position,
                old_element: self.old_element,
                new_position: self.new_position,
                new_element: None,
            },
            '+' | '>' => Self {
                action: '+',
                old_position: self.old_position,
                old_element: None,
                new_position: self.new_position,
                new_element: self.new_element,
            },
            _ => self,
        }
    }
}

fn is_valid_action(action: char) -> bool {
    matches!(action, '=' | '-' | '+' | '!' | '>' | '<')
}

/// Why a patch could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchError {
    InvalidAction(char),
    InvalidPosition,
    PatchsetTooComplex,
    CannotDetermineDirection,
    CannotNormalise(String),
    OutOfBounds { position: usize, length: usize },
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatchError::InvalidAction(action) => write!(f, "Invalid Change Action '{action}'"),
            PatchError::InvalidPosition => f.write_str("Invalid Position Type"),
            PatchError::PatchsetTooComplex => f.write_str("Patchset too complex"),
            PatchError::CannotDetermineDirection => f.write_str(
                "The provided patchset does not appear to apply to the provided enumerable as either source or destination value.",
            ),
            PatchError::CannotNormalise(message) => write!(f, "{message}"),
            PatchError::OutOfBounds { position, length } => {
                write!(f, "patch position {position} is outside sequence length {length}")
            }
        }
    }
}

impl std::error::Error for PatchError {}

/// Direction for applying a patchset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchDirection {
    Patch,
    Unpatch,
}

/// Length of the longest common subsequence of two slices.
pub fn lcs_length<T: PartialEq>(old: &[T], new: &[T]) -> usize {
    let mut previous = vec![0usize; new.len() + 1];
    let mut current = vec![0usize; new.len() + 1];
    for old_item in old {
        for (j, new_item) in new.iter().enumerate() {
            current[j + 1] = if old_item == new_item {
                previous[j] + 1
            } else {
                previous[j + 1].max(current[j])
            };
        }
        std::mem::swap(&mut previous, &mut current);
        current.fill(0);
    }
    previous[new.len()]
}

/// Return the legacy minimal edit script from the dynamic-programming LCS
/// table.
///
/// Deletions are emitted before insertions when both choices keep the same
/// LCS length, so replacements read as a delete followed by an insert.
/// This function includes `Equal` entries. For Ruby-compatible hunks, use
/// [`diff_hunks`].
pub fn diff<T: PartialEq + Clone>(old: &[T], new: &[T]) -> Vec<Change<T>> {
    let n = old.len();
    let m = new.len();
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if old[i] == new[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut changes = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old[i] == new[j] {
            changes.push(Change::Equal {
                old_index: i,
                new_index: j,
                value: old[i].clone(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            changes.push(Change::Delete {
                old_index: i,
                value: old[i].clone(),
            });
            i += 1;
        } else {
            changes.push(Change::Insert {
                new_index: j,
                value: new[j].clone(),
            });
            j += 1;
        }
    }
    while i < n {
        changes.push(Change::Delete {
            old_index: i,
            value: old[i].clone(),
        });
        i += 1;
    }
    while j < m {
        changes.push(Change::Insert {
            new_index: j,
            value: new[j].clone(),
        });
        j += 1;
    }
    changes
}

/// The match vector used by the Ruby gem's `Internals.lcs`: for each old
/// index, the matched new index or `None`.
///
/// This uses the same Hunt-Szymanski style algorithm as diff-lcs, including
/// common prefix/suffix trimming and tie-breaking for repeated elements.
pub fn lcs_indices<T: Eq + std::hash::Hash>(old: &[T], new: &[T]) -> Vec<Option<usize>> {
    fn set_match(vector: &mut Vec<Option<usize>>, index: usize, value: usize) {
        if vector.len() <= index {
            vector.resize(index + 1, None);
        }
        vector[index] = Some(value);
    }

    let mut vector: Vec<Option<usize>> = Vec::new();
    if old.is_empty() || new.is_empty() {
        return vector;
    }

    let mut a_start = 0isize;
    let mut b_start = 0isize;
    let mut a_finish = old.len() as isize - 1;
    let mut b_finish = new.len() as isize - 1;

    while a_start <= a_finish
        && b_start <= b_finish
        && old[a_start as usize] == new[b_start as usize]
    {
        set_match(&mut vector, a_start as usize, b_start as usize);
        a_start += 1;
        b_start += 1;
    }
    while a_start <= a_finish
        && b_start <= b_finish
        && old[a_finish as usize] == new[b_finish as usize]
    {
        set_match(&mut vector, a_finish as usize, b_finish as usize);
        a_finish -= 1;
        b_finish -= 1;
    }

    if a_start > a_finish || b_start > b_finish {
        return vector;
    }

    let mut b_matches: HashMap<&T, Vec<usize>> = HashMap::new();
    for j in b_start..=b_finish {
        b_matches
            .entry(&new[j as usize])
            .or_default()
            .push(j as usize);
    }

    let mut thresh: Vec<usize> = Vec::new();
    // Each link stores (previous link index, old index, new index).
    let mut links: Vec<(Option<usize>, usize, usize)> = Vec::new();

    for i in a_start..=a_finish {
        let Some(bm) = b_matches.get(&old[i as usize]) else {
            continue;
        };
        let mut limit = thresh.len() as isize - 1;
        let mut m = bm.len() as isize - 1;
        while m >= 0 {
            let mut j = bm[m as usize];
            let k: Option<usize>;
            if thresh.is_empty() || j > *thresh.last().unwrap() {
                k = Some(thresh.len());
            } else {
                let mut high = limit;
                let mut step = 1isize;
                let mut low = high - step;
                while low >= 0 && thresh[low as usize] >= j {
                    high = low;
                    step *= 2;
                    low = high - step;
                }
                low = if low < 0 { 0 } else { low + 1 };
                while low < high {
                    let mid = (low + high) / 2;
                    if thresh[mid as usize] < j {
                        low = mid + 1;
                    } else {
                        high = mid;
                    }
                }
                let low_idx = low as usize;
                if thresh[low_idx] == j {
                    k = None;
                    limit = low;
                } else {
                    k = Some(low_idx);
                }
            }

            if let Some(slot) = k {
                let lower = if slot > 0 {
                    thresh[slot - 1] as isize
                } else {
                    -1
                };
                if m > 0 && bm[(m - 1) as usize] as isize > lower {
                    let first = bm.partition_point(|&pos| pos as isize <= lower);
                    m = first as isize;
                    j = bm[m as usize];
                }
                if thresh.len() <= slot {
                    thresh.resize(slot + 1, 0);
                    links.resize(slot + 1, (None, 0, 0));
                }
                thresh[slot] = j;
                links[slot] = (if slot > 0 { Some(slot - 1) } else { None }, i as usize, j);
                limit = slot as isize;
            }
            m -= 1;
        }
    }

    if let Some(mut link) = thresh.len().checked_sub(1) {
        loop {
            let (previous, i, j) = links[link];
            set_match(&mut vector, i, j);
            match previous {
                Some(next) => link = next,
                None => break,
            }
        }
    }

    vector
}

/// Return the longest common subsequence of two sequences as values.
pub fn lcs<T: Clone + Eq + std::hash::Hash>(old: &[T], new: &[T]) -> Vec<T> {
    lcs_indices(old, new)
        .into_iter()
        .enumerate()
        .filter_map(|(i, j)| j.map(|_| old[i].clone()))
        .collect()
}

/// Return the Ruby-compatible diff hunks.
///
/// Each hunk contains only `Delete` and `Insert` changes, grouped between
/// matches, exactly like `Diff::LCS.diff(seq1, seq2)`.
pub fn diff_hunks<T: Clone + Eq + std::hash::Hash>(old: &[T], new: &[T]) -> Vec<Vec<Change<T>>> {
    let matches = lcs_indices(old, new);
    let mut hunks = Vec::new();
    let mut hunk = Vec::new();
    let mut a_i = 0usize;
    let mut b_j = 0usize;

    for b_line in matches {
        if let Some(matched) = b_line {
            while b_j < matched {
                hunk.push(Change::Insert {
                    new_index: b_j,
                    value: new[b_j].clone(),
                });
                b_j += 1;
            }
            if !hunk.is_empty() {
                hunks.push(std::mem::take(&mut hunk));
            }
            b_j += 1;
        } else if let Some(value) = old.get(a_i) {
            hunk.push(Change::Delete {
                old_index: a_i,
                value: value.clone(),
            });
        }
        a_i += 1;
    }

    while a_i < old.len() || b_j < new.len() {
        if a_i < old.len() {
            hunk.push(Change::Delete {
                old_index: a_i,
                value: old[a_i].clone(),
            });
            a_i += 1;
        }
        if b_j < new.len() {
            hunk.push(Change::Insert {
                new_index: b_j,
                value: new[b_j].clone(),
            });
            b_j += 1;
        }
    }
    if !hunk.is_empty() {
        hunks.push(hunk);
    }
    hunks
}

/// Return the side-by-side changes, like `Diff::LCS.sdiff`.
pub fn sdiff<T: Clone + Eq + std::hash::Hash>(old: &[T], new: &[T]) -> Vec<ContextChange<T>> {
    let matches = lcs_indices(old, new);
    let mut changes = Vec::new();
    let mut a_i = 0usize;
    let mut b_j = 0usize;
    let mut m_a = 0usize;

    loop {
        while m_a < matches.len() && matches[m_a].is_none() {
            m_a += 1;
        }
        let last = m_a >= matches.len();
        let m_b = if last {
            new.len()
        } else {
            matches[m_a].unwrap_or(0)
        };
        let target_a = if last { old.len() } else { m_a };

        while a_i < target_a || b_j < m_b {
            if a_i < target_a && b_j < m_b {
                changes.push(ContextChange {
                    action: '!',
                    old_position: Some(a_i),
                    old_element: Some(old[a_i].clone()),
                    new_position: Some(b_j),
                    new_element: Some(new[b_j].clone()),
                });
                a_i += 1;
                b_j += 1;
            } else if a_i < target_a {
                changes.push(ContextChange {
                    action: '-',
                    old_position: Some(a_i),
                    old_element: Some(old[a_i].clone()),
                    new_position: Some(b_j),
                    new_element: None,
                });
                a_i += 1;
            } else {
                changes.push(ContextChange {
                    action: '+',
                    old_position: Some(a_i),
                    old_element: None,
                    new_position: Some(b_j),
                    new_element: Some(new[b_j].clone()),
                });
                b_j += 1;
            }
        }

        if last {
            break;
        }
        changes.push(ContextChange {
            action: '=',
            old_position: Some(a_i),
            old_element: Some(old[a_i].clone()),
            new_position: Some(b_j),
            new_element: Some(new[b_j].clone()),
        });
        a_i += 1;
        b_j += 1;
        m_a += 1;
    }

    changes
}

/// Group changes by hunks for `diff(seq1, seq2, ContextDiffCallbacks)`.
pub fn diff_context_hunks<T: Clone + Eq + std::hash::Hash>(
    old: &[T],
    new: &[T],
) -> Vec<Vec<ContextChange<T>>> {
    struct Collector<T> {
        hunks: Vec<Vec<ContextChange<T>>>,
        hunk: Vec<ContextChange<T>>,
    }
    impl<T> Collector<T> {
        fn flush(&mut self) {
            if !self.hunk.is_empty() {
                self.hunks.push(std::mem::take(&mut self.hunk));
            }
        }
    }
    impl<T> SequenceCallbacks<T> for Collector<T> {
        fn match_(&mut self, _event: ContextChange<T>) {
            self.flush();
        }
        fn discard_a(&mut self, event: ContextChange<T>) {
            self.hunk.push(event.simplify());
        }
        fn discard_b(&mut self, event: ContextChange<T>) {
            self.hunk.push(event.simplify());
        }
    }
    let mut collector = Collector {
        hunks: Vec::new(),
        hunk: Vec::new(),
    };
    traverse_sequences(old, new, &mut collector);
    collector.flush();
    collector.hunks
}

/// Group changes by hunks for `sdiff(seq1, seq2, ContextDiffCallbacks)`.
pub fn sdiff_context_hunks<T: Clone + Eq + std::hash::Hash>(
    old: &[T],
    new: &[T],
) -> Vec<Vec<ContextChange<T>>> {
    struct Collector<T> {
        hunks: Vec<Vec<ContextChange<T>>>,
        hunk: Vec<ContextChange<T>>,
    }
    impl<T> Collector<T> {
        fn flush(&mut self) {
            if !self.hunk.is_empty() {
                self.hunks.push(std::mem::take(&mut self.hunk));
            }
        }
    }
    impl<T> BalancedCallbacks<T> for Collector<T> {
        fn match_(&mut self, _event: ContextChange<T>) {
            self.flush();
        }
        fn discard_a(&mut self, event: ContextChange<T>) {
            self.hunk.push(event.simplify());
        }
        fn discard_b(&mut self, event: ContextChange<T>) {
            self.hunk.push(event.simplify());
        }
        fn change(&mut self, event: ContextChange<T>) {
            self.hunk.push(event.simplify());
        }
    }
    let mut collector = Collector {
        hunks: Vec::new(),
        hunk: Vec::new(),
    };
    traverse_balanced(old, new, &mut collector);
    collector.flush();
    collector.hunks
}

/// Callback interface for [`traverse_sequences`].
pub trait SequenceCallbacks<T> {
    fn match_(&mut self, event: ContextChange<T>);
    fn discard_a(&mut self, event: ContextChange<T>);
    fn discard_b(&mut self, event: ContextChange<T>);

    /// Return `true` after handling the event to mark `finished_a` as run.
    fn finished_a(&mut self, _event: ContextChange<T>) -> bool {
        false
    }

    /// Return `true` after handling the event to mark `finished_b` as run.
    fn finished_b(&mut self, _event: ContextChange<T>) -> bool {
        false
    }
}

/// Traverse sequence matches/discards with a callback object.
pub fn traverse_sequences<T, C>(old: &[T], new: &[T], callbacks: &mut C)
where
    T: Clone + Eq + std::hash::Hash,
    C: SequenceCallbacks<T>,
{
    let matches = lcs_indices(old, new);
    let mut run_finished_a = false;
    let mut run_finished_b = false;
    let a_size = old.len();
    let b_size = new.len();
    let mut a_i = 0usize;
    let mut b_j = 0usize;

    for b_line in matches {
        if let Some(b_line) = b_line {
            let a_x = old.get(a_i).cloned();
            while b_j < b_line {
                let b_x = new.get(b_j).cloned();
                callbacks.discard_b(ContextChange {
                    action: '+',
                    old_position: Some(a_i),
                    old_element: a_x.clone(),
                    new_position: Some(b_j),
                    new_element: b_x,
                });
                b_j += 1;
            }
            let b_x = new.get(b_j).cloned();
            callbacks.match_(ContextChange {
                action: '=',
                old_position: Some(a_i),
                old_element: a_x,
                new_position: Some(b_j),
                new_element: b_x,
            });
            b_j += 1;
        } else if let Some(a_x) = old.get(a_i).cloned() {
            let b_x = new.get(b_j).cloned();
            callbacks.discard_a(ContextChange {
                action: '-',
                old_position: Some(a_i),
                old_element: Some(a_x),
                new_position: Some(b_j),
                new_element: b_x,
            });
        }
        a_i += 1;
    }

    while a_i < a_size || b_j < b_size {
        if a_i == a_size && b_j < b_size {
            if !run_finished_a {
                let event = ContextChange {
                    action: '>',
                    old_position: a_size.checked_sub(1),
                    old_element: old.last().cloned(),
                    new_position: Some(b_j),
                    new_element: new.get(b_j).cloned(),
                };
                if callbacks.finished_a(event) {
                    run_finished_a = true;
                } else {
                    let a_x = old.get(a_i).cloned();
                    loop {
                        let b_x = new.get(b_j).cloned();
                        callbacks.discard_b(ContextChange {
                            action: '+',
                            old_position: Some(a_i),
                            old_element: a_x.clone(),
                            new_position: Some(b_j),
                            new_element: b_x,
                        });
                        b_j += 1;
                        if b_j >= b_size {
                            break;
                        }
                    }
                }
            } else {
                let a_x = old.get(a_i).cloned();
                loop {
                    let b_x = new.get(b_j).cloned();
                    callbacks.discard_b(ContextChange {
                        action: '+',
                        old_position: Some(a_i),
                        old_element: a_x.clone(),
                        new_position: Some(b_j),
                        new_element: b_x,
                    });
                    b_j += 1;
                    if b_j >= b_size {
                        break;
                    }
                }
            }
        }

        if b_j == b_size && a_i < a_size {
            if !run_finished_b {
                let event = ContextChange {
                    action: '<',
                    old_position: Some(a_i),
                    old_element: old.get(a_i).cloned(),
                    new_position: b_size.checked_sub(1),
                    new_element: new.last().cloned(),
                };
                if callbacks.finished_b(event) {
                    run_finished_b = true;
                } else {
                    let b_x = new.get(b_j).cloned();
                    loop {
                        let a_x = old.get(a_i).cloned();
                        callbacks.discard_a(ContextChange {
                            action: '-',
                            old_position: Some(a_i),
                            old_element: a_x,
                            new_position: Some(b_j),
                            new_element: b_x.clone(),
                        });
                        a_i += 1;
                        if a_i >= a_size {
                            break;
                        }
                    }
                }
            } else {
                let b_x = new.get(b_j).cloned();
                loop {
                    let a_x = old.get(a_i).cloned();
                    callbacks.discard_a(ContextChange {
                        action: '-',
                        old_position: Some(a_i),
                        old_element: a_x,
                        new_position: Some(b_j),
                        new_element: b_x.clone(),
                    });
                    a_i += 1;
                    if a_i >= a_size {
                        break;
                    }
                }
            }
        }

        if a_i < a_size {
            let a_x = old.get(a_i).cloned();
            let b_x = new.get(b_j).cloned();
            callbacks.discard_a(ContextChange {
                action: '-',
                old_position: Some(a_i),
                old_element: a_x,
                new_position: Some(b_j),
                new_element: b_x,
            });
            a_i += 1;
        }

        if b_j < b_size {
            let a_x = old.get(a_i).cloned();
            let b_x = new.get(b_j).cloned();
            callbacks.discard_b(ContextChange {
                action: '+',
                old_position: Some(a_i),
                old_element: a_x,
                new_position: Some(b_j),
                new_element: b_x,
            });
            b_j += 1;
        }
    }
}

/// Callback interface for [`traverse_balanced`].
pub trait BalancedCallbacks<T> {
    fn match_(&mut self, event: ContextChange<T>);
    fn discard_a(&mut self, event: ContextChange<T>);
    fn discard_b(&mut self, event: ContextChange<T>);

    fn has_change(&self) -> bool {
        true
    }

    fn change(&mut self, _event: ContextChange<T>) {}
}

/// Traverse the sequences using the balanced (changed-element) algorithm.
pub fn traverse_balanced<T, C>(old: &[T], new: &[T], callbacks: &mut C)
where
    T: Clone + Eq + std::hash::Hash,
    C: BalancedCallbacks<T>,
{
    let matches = lcs_indices(old, new);
    let change_callback = callbacks.has_change();
    let a_size = old.len();
    let b_size = new.len();
    let mut a_i = 0usize;
    let mut b_j = 0usize;
    let mut m_a: isize = -1;

    loop {
        loop {
            m_a += 1;
            if !(m_a < matches.len() as isize && matches[m_a as usize].is_none()) {
                break;
            }
        }
        if m_a >= matches.len() as isize {
            break;
        }
        let m_b = matches[m_a as usize].unwrap_or(0);
        let m_a_u = m_a as usize;

        while a_i < m_a_u || b_j < m_b {
            let a_x = old.get(a_i).cloned();
            let b_x = new.get(b_j).cloned();
            if a_i < m_a_u && b_j < m_b {
                if change_callback {
                    callbacks.change(ContextChange {
                        action: '!',
                        old_position: Some(a_i),
                        old_element: a_x,
                        new_position: Some(b_j),
                        new_element: b_x,
                    });
                    a_i += 1;
                } else {
                    callbacks.discard_a(ContextChange {
                        action: '-',
                        old_position: Some(a_i),
                        old_element: a_x,
                        new_position: Some(b_j),
                        new_element: b_x.clone(),
                    });
                    a_i += 1;
                    let a_x2 = old.get(a_i).cloned();
                    callbacks.discard_b(ContextChange {
                        action: '+',
                        old_position: Some(a_i),
                        old_element: a_x2,
                        new_position: Some(b_j),
                        new_element: b_x,
                    });
                }
                b_j += 1;
            } else if a_i < m_a_u {
                callbacks.discard_a(ContextChange {
                    action: '-',
                    old_position: Some(a_i),
                    old_element: a_x,
                    new_position: Some(b_j),
                    new_element: b_x,
                });
                a_i += 1;
            } else {
                callbacks.discard_b(ContextChange {
                    action: '+',
                    old_position: Some(a_i),
                    old_element: a_x,
                    new_position: Some(b_j),
                    new_element: b_x,
                });
                b_j += 1;
            }
        }

        callbacks.match_(ContextChange {
            action: '=',
            old_position: Some(a_i),
            old_element: old.get(a_i).cloned(),
            new_position: Some(b_j),
            new_element: new.get(b_j).cloned(),
        });
        a_i += 1;
        b_j += 1;
    }

    while a_i < a_size || b_j < b_size {
        let a_x = old.get(a_i).cloned();
        let b_x = new.get(b_j).cloned();
        if a_i < a_size && b_j < b_size {
            if change_callback {
                callbacks.change(ContextChange {
                    action: '!',
                    old_position: Some(a_i),
                    old_element: a_x,
                    new_position: Some(b_j),
                    new_element: b_x,
                });
                a_i += 1;
            } else {
                callbacks.discard_a(ContextChange {
                    action: '-',
                    old_position: Some(a_i),
                    old_element: a_x,
                    new_position: Some(b_j),
                    new_element: b_x.clone(),
                });
                a_i += 1;
                let a_x2 = old.get(a_i).cloned();
                callbacks.discard_b(ContextChange {
                    action: '+',
                    old_position: Some(a_i),
                    old_element: a_x2,
                    new_position: Some(b_j),
                    new_element: b_x,
                });
            }
            b_j += 1;
        } else if a_i < a_size {
            callbacks.discard_a(ContextChange {
                action: '-',
                old_position: Some(a_i),
                old_element: a_x,
                new_position: Some(b_j),
                new_element: b_x,
            });
            a_i += 1;
        } else {
            callbacks.discard_b(ContextChange {
                action: '+',
                old_position: Some(a_i),
                old_element: a_x,
                new_position: Some(b_j),
                new_element: b_x,
            });
            b_j += 1;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SimpleChange<T> {
    action: char,
    position: usize,
    element: T,
}

fn simple_changes<T: Clone>(changes: &[Change<T>]) -> Result<Vec<SimpleChange<T>>, PatchError> {
    let mut out = Vec::new();
    for change in changes {
        match change {
            Change::Equal { .. } => {}
            Change::Delete { old_index, value } => out.push(SimpleChange {
                action: '-',
                position: *old_index,
                element: value.clone(),
            }),
            Change::Insert { new_index, value } => out.push(SimpleChange {
                action: '+',
                position: *new_index,
                element: value.clone(),
            }),
        }
    }
    Ok(out)
}

fn mapped_action(action: char, direction: PatchDirection) -> Result<char, PatchError> {
    if !matches!(action, '=' | '-' | '+' | '!') {
        return Err(PatchError::InvalidAction(action));
    }
    Ok(match (action, direction) {
        ('+', PatchDirection::Unpatch) => '-',
        ('-', PatchDirection::Unpatch) => '+',
        _ => action,
    })
}

fn intuit_changes_direction<T: Clone + PartialEq>(
    src: &[T],
    changes: &[SimpleChange<T>],
    limit: Option<usize>,
) -> Result<PatchDirection, PatchError> {
    let (mut left_match, mut left_miss, mut right_match, mut right_miss) =
        (0usize, 0usize, 0usize, 0usize);
    for (index, change) in changes.iter().enumerate() {
        let count = index + 1;
        let element = src.get(change.position);
        match change.action {
            '-' if element == Some(&change.element) => left_match += 1,
            '-' => left_miss += 1,
            '+' if element == Some(&change.element) => right_match += 1,
            '+' => right_miss += 1,
            '=' if element != Some(&change.element) => {
                left_miss += 1;
                right_miss += 1;
            }
            _ => {}
        }
        if limit.is_some_and(|limit| count > limit) {
            break;
        }
    }
    choose_direction(left_match, left_miss, right_match, right_miss)
}

fn choose_direction(
    left_match: usize,
    left_miss: usize,
    right_match: usize,
    right_miss: usize,
) -> Result<PatchDirection, PatchError> {
    let no_left = left_match == 0 && left_miss > 0;
    let no_right = right_match == 0 && right_miss > 0;
    if !no_left && no_right {
        return Ok(PatchDirection::Patch);
    }
    if no_left && !no_right {
        return Ok(PatchDirection::Unpatch);
    }
    match left_match.cmp(&right_match) {
        std::cmp::Ordering::Greater => {
            if left_miss == 0 {
                Ok(PatchDirection::Patch)
            } else {
                Ok(PatchDirection::Unpatch)
            }
        }
        std::cmp::Ordering::Less => {
            if right_miss == 0 {
                Ok(PatchDirection::Unpatch)
            } else {
                Ok(PatchDirection::Patch)
            }
        }
        std::cmp::Ordering::Equal => Err(PatchError::CannotDetermineDirection),
    }
}

fn intuit_context_direction<T: Clone + PartialEq>(
    src: &[T],
    changes: &[ContextChange<T>],
    limit: Option<usize>,
) -> Result<PatchDirection, PatchError> {
    let (mut left_match, mut left_miss, mut right_match, mut right_miss) =
        (0usize, 0usize, 0usize, 0usize);
    for (index, change) in changes.iter().enumerate() {
        let count = index + 1;
        let le = change.old_position.and_then(|p| src.get(p));
        let re = change.new_position.and_then(|p| src.get(p));
        match change.action {
            '-' if le == change.old_element.as_ref() => left_match += 1,
            '-' => left_miss += 1,
            '+' if re == change.new_element.as_ref() => right_match += 1,
            '+' => right_miss += 1,
            '=' => {
                left_miss += usize::from(le != change.old_element.as_ref());
                right_miss += usize::from(re != change.new_element.as_ref());
            }
            '!' if le == change.old_element.as_ref() => left_match += 1,
            '!' if re == change.new_element.as_ref() => right_match += 1,
            '!' => {
                left_miss += 1;
                right_miss += 1;
            }
            _ => {}
        }
        if limit.is_some_and(|limit| count > limit) {
            break;
        }
    }
    choose_direction(left_match, left_miss, right_match, right_miss)
}

fn apply_simple<T: Clone + PartialEq>(
    src: &[T],
    changes: &[SimpleChange<T>],
    direction: PatchDirection,
) -> Result<Vec<T>, PatchError> {
    let mut res = Vec::new();
    let mut a_i = 0usize;
    let mut b_j = 0usize;
    for change in changes {
        let action = mapped_action(change.action, direction)?;
        match action {
            '-' => {
                while a_i < change.position {
                    let item = src.get(a_i).ok_or(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    })?;
                    res.push(item.clone());
                    a_i += 1;
                    b_j += 1;
                }
                if a_i >= src.len() {
                    return Err(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    });
                }
                a_i += 1;
            }
            '+' => {
                while b_j < change.position {
                    let item = src.get(a_i).ok_or(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    })?;
                    res.push(item.clone());
                    a_i += 1;
                    b_j += 1;
                }
                b_j += 1;
                res.push(change.element.clone());
            }
            '=' => {}
            _ => return Err(PatchError::InvalidAction(change.action)),
        }
    }
    while a_i < src.len() {
        res.push(src[a_i].clone());
        a_i += 1;
    }
    Ok(res)
}

fn apply_context<T: Clone + PartialEq>(
    src: &[T],
    changes: &[ContextChange<T>],
    direction: PatchDirection,
) -> Result<Vec<T>, PatchError> {
    let mut res = Vec::new();
    let mut a_i = 0usize;
    let mut b_j = 0usize;
    for change in changes {
        let action = mapped_action(change.action, direction)?;
        let (element, op, np) = match direction {
            PatchDirection::Patch => (
                change.new_element.as_ref(),
                change.old_position,
                change.new_position,
            ),
            PatchDirection::Unpatch => (
                change.old_element.as_ref(),
                change.new_position,
                change.old_position,
            ),
        };
        match action {
            '-' => {
                let op = op.ok_or(PatchError::InvalidPosition)?;
                while a_i < op {
                    let item = src.get(a_i).ok_or(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    })?;
                    res.push(item.clone());
                    a_i += 1;
                    b_j += 1;
                }
                if a_i >= src.len() {
                    return Err(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    });
                }
                a_i += 1;
            }
            '+' => {
                let np = np.ok_or(PatchError::InvalidPosition)?;
                while b_j < np {
                    let item = src.get(a_i).ok_or(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    })?;
                    res.push(item.clone());
                    a_i += 1;
                    b_j += 1;
                }
                let element = element.cloned().ok_or(PatchError::InvalidPosition)?;
                res.push(element);
                b_j += 1;
            }
            '=' => {
                let element = element.cloned().ok_or(PatchError::InvalidPosition)?;
                res.push(element);
                a_i += 1;
                b_j += 1;
            }
            '!' => {
                let op = op.ok_or(PatchError::InvalidPosition)?;
                while a_i < op {
                    let item = src.get(a_i).ok_or(PatchError::OutOfBounds {
                        position: a_i,
                        length: src.len(),
                    })?;
                    res.push(item.clone());
                    a_i += 1;
                    b_j += 1;
                }
                let element = element.cloned().ok_or(PatchError::InvalidPosition)?;
                a_i += 1;
                b_j += 1;
                res.push(element);
            }
            _ => return Err(PatchError::InvalidAction(change.action)),
        }
    }
    while a_i < src.len() {
        res.push(src[a_i].clone());
        a_i += 1;
    }
    Ok(res)
}

/// Apply a flat change list or hunks to `src`.
///
/// Pass `None` to discover the direction like `Diff::LCS.patch`.
pub fn patch<T: Clone + PartialEq>(
    src: &[T],
    changes: &[Change<T>],
    direction: Option<PatchDirection>,
) -> Result<Vec<T>, PatchError> {
    let simple = simple_changes(changes)?;
    if simple.is_empty() {
        return Ok(src.to_vec());
    }
    let direction = match direction {
        Some(direction) => direction,
        None => intuit_changes_direction(src, &simple, None)?,
    };
    apply_simple(src, &simple, direction)
}

/// Apply a Ruby-style hunk list to `src`.
pub fn patch_hunks<T: Clone + PartialEq>(
    src: &[T],
    hunks: &[Vec<Change<T>>],
    direction: Option<PatchDirection>,
) -> Result<Vec<T>, PatchError> {
    let flattened: Vec<Change<T>> = hunks.iter().flatten().cloned().collect();
    patch(src, &flattened, direction)
}

/// Apply the output of [`sdiff`] to `src`.
pub fn patch_sdiff<T: Clone + PartialEq>(
    src: &[T],
    changes: &[ContextChange<T>],
    direction: Option<PatchDirection>,
) -> Result<Vec<T>, PatchError> {
    if changes.is_empty() || changes.iter().all(|c| c.action == '=') {
        return Ok(src.to_vec());
    }
    for change in changes {
        if !is_valid_action(change.action) {
            return Err(PatchError::InvalidAction(change.action));
        }
    }
    let direction = match direction {
        Some(direction) => direction,
        None => intuit_context_direction(src, changes, None)?,
    };
    apply_context(src, changes, direction)
}

/// Always apply a patch in the forward direction.
pub fn patch_bang<T: Clone + PartialEq>(
    src: &[T],
    changes: &[Change<T>],
) -> Result<Vec<T>, PatchError> {
    patch(src, changes, Some(PatchDirection::Patch))
}

/// Always unapply a patch.
pub fn unpatch_bang<T: Clone + PartialEq>(
    src: &[T],
    changes: &[Change<T>],
) -> Result<Vec<T>, PatchError> {
    patch(src, changes, Some(PatchDirection::Unpatch))
}

/// Always apply a context-change patch in the forward direction.
pub fn patch_sdiff_bang<T: Clone + PartialEq>(
    src: &[T],
    changes: &[ContextChange<T>],
) -> Result<Vec<T>, PatchError> {
    patch_sdiff(src, changes, Some(PatchDirection::Patch))
}

/// Always unapply a context-change patch.
pub fn unpatch_sdiff_bang<T: Clone + PartialEq>(
    src: &[T],
    changes: &[ContextChange<T>],
) -> Result<Vec<T>, PatchError> {
    patch_sdiff(src, changes, Some(PatchDirection::Unpatch))
}

/// A block of removes and inserts used by [`Hunk`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HunkBlock<T> {
    pub changes: Vec<Change<T>>,
    pub remove: Vec<Change<T>>,
    pub insert: Vec<Change<T>>,
}

impl<T: Clone> HunkBlock<T> {
    pub fn from_chunk(chunk: &[Change<T>]) -> Self {
        let mut remove = Vec::new();
        let mut insert = Vec::new();
        for change in chunk {
            match change {
                Change::Delete { .. } => remove.push(change.clone()),
                Change::Insert { .. } => insert.push(change.clone()),
                _ => {}
            }
        }
        Self {
            changes: chunk.to_vec(),
            remove,
            insert,
        }
    }

    pub fn diff_size(&self) -> isize {
        self.insert.len() as isize - self.remove.len() as isize
    }

    pub fn op(&self) -> char {
        match (self.remove.is_empty(), self.insert.is_empty()) {
            (true, true) => '^',
            (false, true) => '-',
            (true, false) => '+',
            (false, false) => '!',
        }
    }
}
