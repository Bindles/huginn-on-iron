//! A focused port of the diff-lcs gem.
//!
//! Computes longest-common-subsequence differences, element changes and
//! unified diff hunks for text. Patch application and HTML diff output are
//! documented gaps.

/// One element-level change between two sequences.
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

/// Return the minimal edit script from the dynamic-programming LCS table.
///
/// Deletions are emitted before insertions when both choices keep the same
/// LCS length, so replacements read as a delete followed by an insert.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpKind {
    Equal,
    Delete,
    Insert,
}

struct Op<'a> {
    kind: OpKind,
    line: &'a str,
    old_no: usize,
    new_no: usize,
}

fn format_range(start: usize, count: usize) -> String {
    if count == 1 {
        start.to_string()
    } else {
        format!("{start},{count}")
    }
}

/// Render a unified diff of two texts, with `context` unchanged lines around
/// each change. Returns an empty string when the texts have the same lines.
///
/// The output starts with `@@` hunks; callers add their own file headers.
/// Carriage returns and a missing final newline are normalised by line
/// splitting.
pub fn unified_diff(old: &str, new: &str, context: usize) -> String {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let changes = diff(&old_lines, &new_lines);
    let mut ops = Vec::with_capacity(changes.len());
    let mut old_no = 1usize;
    let mut new_no = 1usize;
    for change in changes {
        match change {
            Change::Equal { value, .. } => {
                ops.push(Op {
                    kind: OpKind::Equal,
                    line: value,
                    old_no,
                    new_no,
                });
                old_no += 1;
                new_no += 1;
            }
            Change::Delete { value, .. } => {
                ops.push(Op {
                    kind: OpKind::Delete,
                    line: value,
                    old_no,
                    new_no,
                });
                old_no += 1;
            }
            Change::Insert { value, .. } => {
                ops.push(Op {
                    kind: OpKind::Insert,
                    line: value,
                    old_no,
                    new_no,
                });
                new_no += 1;
            }
        }
    }
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, op)| op.kind != OpKind::Equal)
        .map(|(index, _)| index)
        .collect();
    if changed.is_empty() {
        return String::new();
    }
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for index in changed {
        let start = index.saturating_sub(context);
        let end = (index + context).min(ops.len() - 1);
        if let Some(last) = ranges.last_mut() {
            if start <= last.1 + 1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        ranges.push((start, end));
    }
    let mut out = String::new();
    for (start, end) in ranges {
        let slice = &ops[start..=end];
        let old_count = slice
            .iter()
            .filter(|op| matches!(op.kind, OpKind::Equal | OpKind::Delete))
            .count();
        let new_count = slice
            .iter()
            .filter(|op| matches!(op.kind, OpKind::Equal | OpKind::Insert))
            .count();
        let old_start = if old_count == 0 {
            slice[0].old_no.saturating_sub(1)
        } else {
            slice[0].old_no
        };
        let new_start = if new_count == 0 {
            slice[0].new_no.saturating_sub(1)
        } else {
            slice[0].new_no
        };
        out.push_str(&format!(
            "@@ -{} +{} @@\n",
            format_range(old_start, old_count),
            format_range(new_start, new_count)
        ));
        for op in slice {
            out.push(match op.kind {
                OpKind::Equal => ' ',
                OpKind::Delete => '-',
                OpKind::Insert => '+',
            });
            out.push_str(op.line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcs_length_handles_classic_sequences() {
        let old = ['A', 'B', 'C', 'B', 'D', 'A', 'B'];
        let new = ['B', 'D', 'C', 'A', 'B', 'A'];
        assert_eq!(lcs_length(&old, &new), 4);
        assert_eq!(lcs_length(&["a"], &["a"]), 1);
        assert_eq!(lcs_length::<i32>(&[], &[1, 2]), 0);
        assert_eq!(lcs_length(&[1, 2, 3], &[1, 2, 3]), 3);
    }

    #[test]
    fn diff_reports_equal_delete_and_insert() {
        let old = ["a", "b", "c"];
        let new = ["a", "x", "c"];
        assert_eq!(
            diff(&old, &new),
            vec![
                Change::Equal {
                    old_index: 0,
                    new_index: 0,
                    value: "a"
                },
                Change::Delete {
                    old_index: 1,
                    value: "b"
                },
                Change::Insert {
                    new_index: 1,
                    value: "x"
                },
                Change::Equal {
                    old_index: 2,
                    new_index: 2,
                    value: "c"
                },
            ]
        );
        assert_eq!(
            diff::<i32>(&[], &[1]),
            vec![Change::Insert {
                new_index: 0,
                value: 1
            }]
        );
        assert_eq!(
            diff(&[1, 2], &[]),
            vec![
                Change::Delete {
                    old_index: 0,
                    value: 1
                },
                Change::Delete {
                    old_index: 1,
                    value: 2
                },
            ]
        );
    }

    #[test]
    fn unified_diff_renders_a_replacement_with_context() {
        let old = "a\nb\nc\n";
        let new = "a\nB\nc\n";
        assert_eq!(
            unified_diff(old, new, 1),
            "@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n"
        );
        assert_eq!(unified_diff("same\nlines\n", "same\nlines\n", 1), "");
    }

    #[test]
    fn unified_diff_handles_pure_insertion_and_deletion_at_edges() {
        assert_eq!(unified_diff("a\n", "x\na\n", 1), "@@ -1 +1,2 @@\n+x\n a\n");
        assert_eq!(unified_diff("a\n", "a\nx\n", 1), "@@ -1 +1,2 @@\n a\n+x\n");
        assert_eq!(unified_diff("", "x\n", 0), "@@ -0,0 +1 @@\n+x\n");
        assert_eq!(unified_diff("x\n", "", 0), "@@ -1 +0,0 @@\n-x\n");
    }

    #[test]
    fn unified_diff_splits_distant_changes_and_merges_close_ones() {
        let old = "a\nb\nc\nd\ne\n";
        let new = "A\nb\nc\nd\nE\n";
        assert_eq!(
            unified_diff(old, new, 0),
            "@@ -1 +1 @@\n-a\n+A\n@@ -5 +5 @@\n-e\n+E\n"
        );
        let old = "a\nb\nc\nd\ne\nf\ng\n";
        let new = "a\nB\nc\nd\ne\nF\ng\n";
        assert_eq!(
            unified_diff(old, new, 1),
            "@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n@@ -5,3 +5,3 @@\n e\n-f\n+F\n g\n"
        );
    }
}
