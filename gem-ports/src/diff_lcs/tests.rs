use super::*;

fn lines(text: &str) -> Vec<String> {
    text.split_inclusive('\n').map(str::to_owned).collect()
}

fn seq1() -> Vec<&'static str> {
    vec!["a", "b", "c", "e", "h", "j", "l", "m", "n", "p"]
}

fn seq2() -> Vec<&'static str> {
    vec!["b", "c", "d", "e", "f", "j", "k", "l", "m", "r", "s", "t"]
}

fn forward_diff() -> Vec<Vec<Change<&'static str>>> {
    use Change::{Delete as D, Insert as I};
    vec![
        vec![D {
            old_index: 0,
            value: "a",
        }],
        vec![I {
            new_index: 2,
            value: "d",
        }],
        vec![
            D {
                old_index: 4,
                value: "h",
            },
            I {
                new_index: 4,
                value: "f",
            },
        ],
        vec![I {
            new_index: 6,
            value: "k",
        }],
        vec![
            D {
                old_index: 8,
                value: "n",
            },
            I {
                new_index: 9,
                value: "r",
            },
            D {
                old_index: 9,
                value: "p",
            },
            I {
                new_index: 10,
                value: "s",
            },
            I {
                new_index: 11,
                value: "t",
            },
        ],
    ]
}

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
fn lcs_arena_handles_long_repeated_sequences() {
    let old: Vec<u16> = (0..600).map(|index| (index % 7) as u16).collect();
    let new: Vec<u16> = (0..650).map(|index| (index % 5) as u16).collect();
    let common = lcs(&old, &new);
    assert!(!common.is_empty());
    assert_eq!(lcs_length(&old, &new), common.len());
}

#[test]
fn legacy_diff_reports_equal_delete_and_insert() {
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
fn lcs_matches_upstream_examples() {
    assert_eq!(lcs(&seq1(), &seq2()), vec!["b", "c", "e", "j", "l", "m"]);
    assert_eq!(lcs(&seq2(), &seq1()), vec!["b", "c", "e", "j", "l", "m"]);
    assert_eq!(
        lcs(&['h', 'e', 'l', 'l', 'o'], &['h', 'e', 'l', 'l', 'o']),
        vec!['h', 'e', 'l', 'l', 'o']
    );
    assert_eq!(lcs(&["xx"], &["xx"]), vec!["xx"]);
    let left: Vec<char> = "xx".chars().collect();
    let right: Vec<char> = "xaxb".chars().collect();
    assert_eq!(lcs(&left, &right), vec!['x', 'x']);
    assert_eq!(lcs_indices(&left, &right), vec![Some(0), Some(2)]);
    assert!(lcs::<i32>(&[], &[1]).is_empty());
}

#[test]
fn diff_hunks_match_upstream_forward_backward_and_empty() {
    assert_eq!(diff_hunks(&seq1(), &seq2()), forward_diff());
    use Change::{Delete as D, Insert as I};
    assert_eq!(
        diff_hunks(&seq2(), &seq1()),
        vec![
            vec![I {
                new_index: 0,
                value: "a"
            }],
            vec![D {
                old_index: 2,
                value: "d"
            }],
            vec![
                D {
                    old_index: 4,
                    value: "f"
                },
                I {
                    new_index: 4,
                    value: "h"
                },
            ],
            vec![D {
                old_index: 6,
                value: "k"
            }],
            vec![
                D {
                    old_index: 9,
                    value: "r"
                },
                I {
                    new_index: 8,
                    value: "n"
                },
                D {
                    old_index: 10,
                    value: "s"
                },
                I {
                    new_index: 9,
                    value: "p"
                },
                D {
                    old_index: 11,
                    value: "t"
                },
            ],
        ]
    );
    let words = vec!["abcd", "efgh", "ijkl", "mnopqrstuvwxyz"];
    assert_eq!(
        diff_hunks(&words, &[]),
        vec![vec![
            D {
                old_index: 0,
                value: "abcd"
            },
            D {
                old_index: 1,
                value: "efgh"
            },
            D {
                old_index: 2,
                value: "ijkl"
            },
            D {
                old_index: 3,
                value: "mnopqrstuvwxyz"
            },
        ]]
    );
    assert_eq!(
        diff_hunks(&[], &words),
        vec![vec![
            I {
                new_index: 0,
                value: "abcd"
            },
            I {
                new_index: 1,
                value: "efgh"
            },
            I {
                new_index: 2,
                value: "ijkl"
            },
            I {
                new_index: 3,
                value: "mnopqrstuvwxyz"
            },
        ]]
    );
    assert!(diff_hunks(&seq1(), &seq1()).is_empty());
    let left: Vec<char> = "xx".chars().collect();
    let right: Vec<char> = "xaxb".chars().collect();
    assert_eq!(
        diff_hunks(&left, &right),
        vec![
            vec![I {
                new_index: 1,
                value: 'a'
            }],
            vec![I {
                new_index: 3,
                value: 'b'
            }],
        ]
    );
}

fn cc(
    action: char,
    old_position: Option<usize>,
    old_element: Option<&'static str>,
    new_position: Option<usize>,
    new_element: Option<&'static str>,
) -> ContextChange<&'static str> {
    ContextChange {
        action,
        old_position,
        old_element,
        new_position,
        new_element,
    }
}

#[test]
fn sdiff_matches_upstream_examples() {
    assert_eq!(
        sdiff(&["a", "b", "c"], &["a", "x", "c"]),
        vec![
            cc('=', Some(0), Some("a"), Some(0), Some("a")),
            cc('!', Some(1), Some("b"), Some(1), Some("x")),
            cc('=', Some(2), Some("c"), Some(2), Some("c")),
        ]
    );
    assert_eq!(
        sdiff(&["a", "e"], &["a", "b", "c", "d", "e"]),
        vec![
            cc('=', Some(0), Some("a"), Some(0), Some("a")),
            cc('+', Some(1), None, Some(1), Some("b")),
            cc('+', Some(1), None, Some(2), Some("c")),
            cc('+', Some(1), None, Some(3), Some("d")),
            cc('=', Some(1), Some("e"), Some(4), Some("e")),
        ]
    );
    assert_eq!(
        sdiff(&["a", "b", "c", "d", "e"], &["a", "e"]),
        vec![
            cc('=', Some(0), Some("a"), Some(0), Some("a")),
            cc('-', Some(1), Some("b"), Some(1), None),
            cc('-', Some(2), Some("c"), Some(1), None),
            cc('-', Some(3), Some("d"), Some(1), None),
            cc('=', Some(4), Some("e"), Some(1), Some("e")),
        ]
    );
    assert_eq!(
        sdiff(&seq1(), &seq2()),
        vec![
            cc('-', Some(0), Some("a"), Some(0), None),
            cc('=', Some(1), Some("b"), Some(0), Some("b")),
            cc('=', Some(2), Some("c"), Some(1), Some("c")),
            cc('+', Some(3), None, Some(2), Some("d")),
            cc('=', Some(3), Some("e"), Some(3), Some("e")),
            cc('!', Some(4), Some("h"), Some(4), Some("f")),
            cc('=', Some(5), Some("j"), Some(5), Some("j")),
            cc('+', Some(6), None, Some(6), Some("k")),
            cc('=', Some(6), Some("l"), Some(7), Some("l")),
            cc('=', Some(7), Some("m"), Some(8), Some("m")),
            cc('!', Some(8), Some("n"), Some(9), Some("r")),
            cc('!', Some(9), Some("p"), Some(10), Some("s")),
            cc('+', Some(10), None, Some(11), Some("t")),
        ]
    );
    assert!(sdiff::<i32>(&[], &[]).is_empty());
}

struct Collector {
    events: Vec<ContextChange<&'static str>>,
    has_finished: bool,
}

impl SequenceCallbacks<&'static str> for Collector {
    fn match_(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn discard_a(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn discard_b(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn finished_a(&mut self, event: ContextChange<&'static str>) -> bool {
        if self.has_finished {
            self.events.push(event);
            true
        } else {
            false
        }
    }
    fn finished_b(&mut self, event: ContextChange<&'static str>) -> bool {
        if self.has_finished {
            self.events.push(event);
            true
        } else {
            false
        }
    }
}

#[test]
fn sequence_traversal_reports_matches_discards_and_finishers() {
    let mut plain = Collector {
        events: Vec::new(),
        has_finished: false,
    };
    traverse_sequences(&["a", "b", "c"], &["a", "x", "c"], &mut plain);
    let actions: Vec<char> = plain.events.iter().map(|event| event.action).collect();
    assert_eq!(actions, vec!['=', '-', '+', '=']);
    assert_eq!(plain.events[0].old_element, Some("a"));
    assert_eq!(plain.events[2].new_element, Some("x"));

    let mut finisher = Collector {
        events: Vec::new(),
        has_finished: true,
    };
    traverse_sequences(&["a", "b"], &["a", "b", "c", "d"], &mut finisher);
    let actions: Vec<char> = finisher.events.iter().map(|event| event.action).collect();
    assert_eq!(actions, vec!['=', '=', '>', '+', '+']);
    assert_eq!(finisher.events[2].old_position, Some(1));
    assert_eq!(finisher.events[2].new_position, Some(2));

    let mut finisher_b = Collector {
        events: Vec::new(),
        has_finished: true,
    };
    traverse_sequences(&["a", "b", "c"], &["a", "b"], &mut finisher_b);
    let actions: Vec<char> = finisher_b.events.iter().map(|event| event.action).collect();
    assert_eq!(actions, vec!['=', '=', '<', '-']);
}

struct BalancedCollector {
    events: Vec<ContextChange<&'static str>>,
    with_change: bool,
}

impl BalancedCallbacks<&'static str> for BalancedCollector {
    fn match_(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn discard_a(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn discard_b(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
    fn has_change(&self) -> bool {
        self.with_change
    }
    fn change(&mut self, event: ContextChange<&'static str>) {
        self.events.push(event);
    }
}

#[test]
fn balanced_traversal_reports_changes_or_paired_discards() {
    let mut changed = BalancedCollector {
        events: Vec::new(),
        with_change: true,
    };
    traverse_balanced(&["a", "b", "c"], &["a", "x", "c"], &mut changed);
    let actions: Vec<char> = changed.events.iter().map(|event| event.action).collect();
    assert_eq!(actions, vec!['=', '!', '=']);
    assert_eq!(changed.events[1].old_element, Some("b"));
    assert_eq!(changed.events[1].new_element, Some("x"));

    let mut paired = BalancedCollector {
        events: Vec::new(),
        with_change: false,
    };
    traverse_balanced(&["a", "b", "c"], &["a", "x", "c"], &mut paired);
    let actions: Vec<char> = paired.events.iter().map(|event| event.action).collect();
    assert_eq!(actions, vec!['=', '-', '+', '=']);
}

#[test]
fn patches_round_trip_diff_hunks_and_unpatch() {
    let a = seq1();
    let b = seq2();
    let hunks = diff_hunks(&a, &b);
    assert_eq!(patch_hunks(&a, &hunks, None).unwrap(), b);
    assert_eq!(
        patch_hunks(&b, &hunks, Some(PatchDirection::Unpatch)).unwrap(),
        a
    );
    let reverse = diff_hunks(&b, &a);
    assert_eq!(patch_hunks(&a, &reverse, None).unwrap(), b);
    assert_eq!(patch_hunks(&b, &reverse, None).unwrap(), a);
    assert_eq!(
        patch_hunks(&a, &hunks, Some(PatchDirection::Patch)).unwrap(),
        b
    );
    assert_eq!(
        patch_hunks(&a, &reverse, Some(PatchDirection::Unpatch)).unwrap(),
        b
    );

    let flat: Vec<Change<&str>> = hunks.iter().flatten().cloned().collect();
    assert_eq!(patch(&a, &flat, None).unwrap(), b);
    assert_eq!(unpatch_bang(&b, &flat).unwrap(), a);
    assert_eq!(patch_bang(&a, &flat).unwrap(), b);
    assert_eq!(patch(&a, &[], None).unwrap(), a);
}

#[test]
fn sdiff_patches_round_trip() {
    let a = ["a", "b", "c", "d", "e"];
    let b = ["a", "x", "e", "f"];
    let changes = sdiff(&a, &b);
    assert_eq!(patch_sdiff(&a, &changes, None).unwrap(), b);
    assert_eq!(
        patch_sdiff(&b, &changes, Some(PatchDirection::Unpatch)).unwrap(),
        a
    );
    assert_eq!(sdiff(&a, &b), {
        let simplified: Vec<ContextChange<&str>> = sdiff(&a, &b)
            .into_iter()
            .map(ContextChange::simplify)
            .collect();
        simplified
    });
    let unchanged = sdiff(&a, &a);
    assert_eq!(patch_sdiff(&a, &unchanged, None).unwrap(), a);
    assert_eq!(patch_sdiff_bang(&a, &changes).unwrap(), b);
    assert_eq!(unpatch_sdiff_bang(&b, &changes).unwrap(), a);
}

#[test]
fn patch_errors_and_large_positions_are_handled() {
    let bad = ContextChange {
        action: '?',
        old_position: Some(0),
        old_element: Some("a"),
        new_position: Some(0),
        new_element: None,
    };
    assert_eq!(
        patch_sdiff(&["a"], &[bad], None),
        Err(PatchError::InvalidAction('?'))
    );
    let ambiguous = vec![
        Change::Delete {
            old_index: 1,
            value: "z",
        },
        Change::Insert {
            new_index: 0,
            value: "q",
        },
    ];
    assert_eq!(
        patch(&["a"], &ambiguous, None),
        Err(PatchError::CannotDetermineDirection)
    );
    // Ruby's patch treats positions past the end like nil/empty slots.
    assert_eq!(
        patch(
            &["a"],
            &[Change::Delete {
                old_index: 5,
                value: "z"
            }],
            None
        ),
        Ok(vec!["a", "z"])
    );
    assert_eq!(
        patch(
            &["a"],
            &[Change::Delete {
                old_index: usize::MAX,
                value: "z"
            }],
            None
        ),
        Ok(vec!["a", "z"])
    );
}

#[test]
fn hunk_output_matches_upstream_unified_context_and_old() {
    let old = lines("Tu a un carté avec {count} itéms");
    let new = lines("Tu a un carte avec {count} items");
    let hunks = Hunk::from_diff(&old, &new, 3);
    assert_eq!(hunks.len(), 1);
    assert_eq!(
        hunks[0].render(DiffFormat::Unified, false),
        "@@ -1 +1 @@\n-Tu a un carté avec {count} itéms\n+Tu a un carte avec {count} items"
    );
    assert_eq!(
        hunks[0].render(DiffFormat::Context, false),
        "***************\n*** 1 ****\n! Tu a un carté avec {count} itéms\n--- 1 ----\n! Tu a un carte avec {count} items"
    );
    assert_eq!(
        hunks[0].render(DiffFormat::Old, false),
        "1c1\n< Tu a un carté avec {count} itéms\n---\n> Tu a un carte avec {count} items\n"
    );
    assert_eq!(
        hunks[0].render(DiffFormat::Unified, true),
        "@@ -1 +1 @@\n-Tu a un carté avec {count} itéms\n+Tu a un carte avec {count} items\n\\ No newline at end of file"
    );
    assert_eq!(
        Hunk::diff_lines(&old, &new, DiffFormat::Unified, 3),
        "@@ -1 +1 @@\n-Tu a un carté avec {count} itéms\n+Tu a un carte avec {count} items\n\\ No newline at end of file\n"
    );
    assert_eq!(
        format_diff(
            "",
            "Tu a un carte avec {count} items\n",
            DiffFormat::Unified,
            3
        ),
        "@@ -0,0 +1 @@\n+Tu a un carte avec {count} items\n"
    );
}

#[test]
fn unified_diff_renders_replacements_context_and_edges() {
    assert_eq!(
        unified_diff("a\nb\nc\n", "a\nB\nc\n", 1),
        "@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n"
    );
    assert_eq!(unified_diff("same\nlines\n", "same\nlines\n", 1), "");
    assert_eq!(unified_diff("a\n", "x\na\n", 1), "@@ -1 +1,2 @@\n+x\n a\n");
    assert_eq!(unified_diff("a\n", "a\nx\n", 1), "@@ -1 +1,2 @@\n a\n+x\n");
    assert_eq!(unified_diff("", "x\n", 0), "@@ -0,0 +1 @@\n+x\n");
    assert_eq!(unified_diff("x\n", "", 0), "@@ -1 +0,0 @@\n-x\n");
    assert_eq!(unified_diff("a\n", "x\na\n", 0), "@@ -0 +1 @@\n+x\n a\n");
    assert_eq!(
        unified_diff("a\nb\nc\n", "x\na\nb\nc\n", 0),
        "@@ -0 +1 @@\n+x\n a\n b\n c\n"
    );
    assert_eq!(
        format_diff("a\nb\nc\n", "a\nB\nc\n", DiffFormat::Context, 1),
        "***************\n*** 1,3 ****\n  a\n! b\n  c\n--- 1,3 ----\n  a\n! B\n  c\n"
    );
    assert_eq!(
        format_diff("a\nb\nc\n", "a\nX\nb\nc\n", DiffFormat::Old, 1),
        "1a2\n> X\n"
    );
}

#[test]
fn unified_diff_marks_missing_final_newlines() {
    assert_eq!(
        unified_diff("a\nb", "a\nB", 1),
        "@@ -1,2 +1,2 @@\n a\n-b\n+B\n\\ No newline at end of file\n"
    );
    assert_eq!(
        unified_diff("a\nb\n", "a\nB", 1),
        "@@ -1,2 +1,2 @@\n a\n-b\n+B\n\\ No newline at end of file\n"
    );
    assert_eq!(
        unified_diff("a\nb", "a\nB\n", 1),
        "@@ -1,2 +1,2 @@\n a\n-b\n\\ No newline at end of file\n+B\n"
    );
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

#[test]
fn hunk_merge_and_overlap_behave_like_upstream() {
    let old = lines("a\nb\nc\nd\ne\nf\ng\n");
    let new = lines("a\nB\nc\nd\ne\nF\ng\n");
    let merged = Hunk::from_diff(&old, &new, 2);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].blocks.len(), 2);
    let separate = Hunk::from_diff(&old, &new, 1);
    assert_eq!(separate.len(), 2);
    assert!(separate[0].overlaps(&separate[0]));
}

#[test]
fn patch_handles_repeated_and_issue_examples() {
    let s1 = vec!["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];
    let s2 = vec!["a", "b", "c", "d", "D", "e", "f", "g", "h", "i", "j", "k"];
    let hunks = diff_hunks(&s1, &s2);
    assert_eq!(patch_hunks(&s1, &hunks, None).unwrap(), s2);
    assert_eq!(patch_hunks(&s2, &hunks, None).unwrap(), s1);
    let reverse = diff_hunks(&s2, &s1);
    assert_eq!(patch_hunks(&s1, &reverse, None).unwrap(), s2);
    assert_eq!(patch_hunks(&s2, &reverse, None).unwrap(), s1);

    let left: Vec<char> = "xx".chars().collect();
    let right: Vec<char> = "xaxb".chars().collect();
    let hunks = diff_hunks(&left, &right);
    assert_eq!(patch_hunks(&left, &hunks, None).unwrap(), right);
    assert_eq!(patch_hunks(&right, &hunks, None).unwrap(), left);
    let sd = sdiff(&left, &right);
    assert_eq!(patch_sdiff(&left, &sd, None).unwrap(), right);
}
