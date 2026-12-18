//! Diff hunk construction and old/unified/context formatting.

use super::{diff_hunks, Change, HunkBlock};

/// Output format for [`Hunk::render`] and the text helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffFormat {
    Old,
    Unified,
    Context,
}

impl std::str::FromStr for DiffFormat {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "old" => Ok(DiffFormat::Old),
            "unified" => Ok(DiffFormat::Unified),
            "context" => Ok(DiffFormat::Context),
            _ => Err(()),
        }
    }
}

/// A hunk covering one or more diff blocks with context lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub blocks: Vec<HunkBlock<String>>,
    pub start_old: isize,
    pub end_old: isize,
    pub start_new: isize,
    pub end_new: isize,
    pub file_length_difference: isize,
    pub max_diff_size: isize,
    data_old: Vec<String>,
    data_new: Vec<String>,
    old_empty: bool,
    new_empty: bool,
}

fn lines_of(text: &str) -> Vec<String> {
    text.split_inclusive('\n').map(str::to_owned).collect()
}

fn chomp(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

fn missing_last_newline(data: &[String]) -> bool {
    if data.len() >= 2 {
        data[data.len() - 2].ends_with('\n') && !data[data.len() - 1].ends_with('\n')
    } else if let Some(last) = data.last() {
        !last.ends_with('\n')
    } else {
        true
    }
}

fn slice_lines(data: &[String], start: isize, end: isize) -> Vec<String> {
    let len = data.len() as isize;
    let start = if start < 0 { len + start } else { start };
    let end = if end < 0 { len + end } else { end };
    if start < 0 || end < 0 || start > end || start >= len {
        return Vec::new();
    }
    let first = start as usize;
    let last = (end as usize).min(data.len() - 1);
    data[first..=last].to_vec()
}

fn block_positions(
    block: &HunkBlock<String>,
    before: isize,
    after: isize,
) -> (isize, isize, isize, isize) {
    let (a1, a2) = if let (Some(first), Some(last)) = (block.remove.first(), block.remove.last()) {
        (
            Some(first.position() as isize),
            Some(last.position() as isize),
        )
    } else {
        (None, None)
    };
    let (b1, b2) = if let (Some(first), Some(last)) = (block.insert.first(), block.insert.last()) {
        (
            Some(first.position() as isize),
            Some(last.position() as isize),
        )
    } else {
        (None, None)
    };
    let start_old = a1.unwrap_or_else(|| b1.unwrap_or(0) - before);
    let end_old = a2.unwrap_or_else(|| b2.unwrap_or(0) - after);
    let start_new = b1.unwrap_or_else(|| a1.unwrap_or(0) + before);
    let end_new = b2.unwrap_or_else(|| a2.unwrap_or(0) + after);
    (start_old, end_old, start_new, end_new)
}

fn line_range(first: isize, last: isize) -> String {
    if first < last {
        format!("{},{}", first + 1, last + 1)
    } else {
        (last + 1).to_string()
    }
}

impl Hunk {
    /// Build a single hunk from one diff piece.
    pub fn from_piece(
        data_old: &[String],
        data_new: &[String],
        piece: &[Change<String>],
        context: usize,
        file_length_difference: isize,
    ) -> Result<Self, String> {
        let block = HunkBlock::from_chunk(piece);
        if block.remove.is_empty() && block.insert.is_empty() {
            return Err(format!(
                "Cannot build a hunk from {piece:?}; has no add or remove actions"
            ));
        }
        let old_empty = data_old.is_empty() || (data_old.len() == 1 && data_old[0].is_empty());
        let new_empty = data_new.is_empty() || (data_new.len() == 1 && data_new[0].is_empty());
        let before = file_length_difference;
        let after = before + block.diff_size();
        let (start_old, end_old, start_new, end_new) = block_positions(&block, before, after);
        let mut hunk = Self {
            max_diff_size: block.diff_size().abs(),
            blocks: vec![block],
            start_old,
            end_old,
            start_new,
            end_new,
            file_length_difference: after,
            data_old: data_old.to_vec(),
            data_new: data_new.to_vec(),
            old_empty,
            new_empty,
        };
        hunk.add_context(context);
        Ok(hunk)
    }

    /// Return hunks for two line sequences, merging hunks that overlap by
    /// context, exactly like `Diff::LCS::Hunk.from_diff`.
    pub fn from_diff(data_old: &[String], data_new: &[String], context: usize) -> Vec<Hunk> {
        let mut hunks: Vec<Hunk> = Vec::new();
        let mut file_length_difference = 0isize;
        for piece in diff_hunks(data_old, data_new) {
            let Ok(mut hunk) =
                Hunk::from_piece(data_old, data_new, &piece, context, file_length_difference)
            else {
                continue;
            };
            file_length_difference = hunk.file_length_difference;
            if context > 0 && hunk.merge(hunks.last()) {
                hunks.pop();
            }
            hunks.push(hunk);
        }
        hunks
    }

    fn add_context(&mut self, context: usize) {
        if context == 0 {
            return;
        }
        let context = context as isize;
        let add_start = context.min(self.start_old);
        self.start_old -= add_start;
        self.start_new -= add_start;
        let old_size = self.data_old.len() as isize;
        let add_end = if self.end_old + context >= old_size {
            old_size - self.end_old - 1
        } else {
            context
        };
        self.end_old += add_end;
        self.end_new += add_end;
    }

    pub fn overlaps(&self, previous: &Hunk) -> bool {
        (self.start_old - previous.end_old) <= 1 || (self.start_new - previous.end_new) <= 1
    }

    /// Merge `previous` into this hunk when their ranges overlap.
    pub fn merge(&mut self, previous: Option<&Hunk>) -> bool {
        let Some(previous) = previous else {
            return false;
        };
        if !self.overlaps(previous) {
            return false;
        }
        self.start_old = previous.start_old;
        self.start_new = previous.start_new;
        let mut blocks = previous.blocks.clone();
        blocks.append(&mut self.blocks);
        self.blocks = blocks;
        true
    }

    /// Render this hunk in the requested format.
    pub fn render(&self, format: DiffFormat, last: bool) -> String {
        match format {
            DiffFormat::Old => self.old_diff(last),
            DiffFormat::Unified => self.unified_diff(last),
            DiffFormat::Context => self.context_diff(last),
        }
    }

    fn old_diff(&self, last: bool) -> String {
        let old_missing = last && !self.old_empty && missing_last_newline(&self.data_old);
        let new_missing = last && !self.new_empty && missing_last_newline(&self.data_new);
        let mut out = String::new();
        let mut before = self.start_new - self.start_old;
        for (index, block) in self.blocks.iter().enumerate() {
            let after = before + block.diff_size();
            let (start_old, end_old, start_new, end_new) = block_positions(block, before, after);
            let last_block = last && index + 1 == self.blocks.len();
            let op = match block.op() {
                '+' => 'a',
                '-' => 'd',
                '!' => 'c',
                other => other,
            };
            out.push_str(&format!(
                "{}{}{}\n",
                line_range(start_old, end_old),
                op,
                line_range(start_new, end_new)
            ));
            if !block.remove.is_empty() {
                for line in slice_lines(&self.data_old, start_old, end_old) {
                    out.push_str("< ");
                    out.push_str(chomp(&line));
                    out.push('\n');
                }
            }
            if last_block && old_missing && !new_missing {
                out.push_str("\\ No newline at end of file\n");
            }
            if block.op() == '!' {
                out.push_str("---\n");
            }
            if !block.insert.is_empty() {
                for line in slice_lines(&self.data_new, start_new, end_new) {
                    out.push_str("> ");
                    out.push_str(chomp(&line));
                    out.push('\n');
                }
            }
            if last_block && new_missing && !old_missing {
                out.push_str("\\ No newline at end of file\n");
            }
            before = after;
        }
        out
    }

    fn unified_range(&self, old: bool) -> String {
        if old && self.old_empty {
            return "0,0".to_string();
        }
        if !old && self.new_empty {
            return "0,0".to_string();
        }
        let (start, end) = if old {
            (self.start_old, self.end_old)
        } else {
            (self.start_new, self.end_new)
        };
        let start = start + 1;
        let end = end + 1;
        let length = end - start + 1;
        if length <= 1 {
            end.to_string()
        } else {
            format!("{start},{length}")
        }
    }

    fn unified_diff(&self, last: bool) -> String {
        let mut out = format!(
            "@@ -{} +{} @@\n",
            self.unified_range(true),
            self.unified_range(false)
        );
        let lo = self.start_old;
        let mut num_added = 0usize;
        let mut num_removed = 0usize;
        let mut outlist: Vec<String> = slice_lines(&self.data_old, self.start_old, self.end_old)
            .iter()
            .map(|line| format!(" {}", chomp(line)))
            .collect();
        let old_missing = last && !self.old_empty && missing_last_newline(&self.data_old);
        let new_missing = last && !self.new_empty && missing_last_newline(&self.data_new);
        let last_block = self.blocks.len().saturating_sub(1);
        for (index, block) in self.blocks.iter().enumerate() {
            for item in &block.remove {
                let offset = item.position() as isize - lo + num_added as isize;
                if offset >= 0 && (offset as usize) < outlist.len() {
                    let line = &mut outlist[offset as usize];
                    if !line.is_empty() {
                        line.replace_range(0..1, "-");
                    }
                }
                num_removed += 1;
            }
            if last && index == last_block && old_missing && !new_missing {
                outlist.push("\\ No newline at end of file".to_string());
                num_removed += 1;
            }
            for item in &block.insert {
                let position = item.position();
                let offset = position as isize - self.start_new + num_removed as isize;
                let offset = offset.max(0) as usize;
                let line = format!(
                    "+{}",
                    chomp(
                        self.data_new
                            .get(position)
                            .map(String::as_str)
                            .unwrap_or("")
                    )
                );
                if offset <= outlist.len() {
                    outlist.insert(offset.min(outlist.len()), line);
                } else {
                    outlist.push(line);
                }
                num_added += 1;
            }
        }
        if last && new_missing {
            outlist.push("\\ No newline at end of file".to_string());
        }
        out.push_str(&outlist.join("\n"));
        out
    }

    fn context_diff(&self, last: bool) -> String {
        let mut out = String::from("***************\n");
        out.push_str(&format!(
            "*** {} ****\n",
            line_range(self.start_old, self.end_old)
        ));
        let new_range = line_range(self.start_new, self.end_new);
        let old_missing = last && missing_last_newline(&self.data_old);
        let new_missing = last && missing_last_newline(&self.data_new);

        let removes: Vec<(usize, &HunkBlock<String>)> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| !block.remove.is_empty())
            .collect();
        if !removes.is_empty() {
            let mut outlist: Vec<String> =
                slice_lines(&self.data_old, self.start_old, self.end_old)
                    .iter()
                    .map(|line| format!("  {}", chomp(line)))
                    .collect();
            let last_block = removes.last().map(|(index, _)| *index);
            for (index, block) in &removes {
                for item in &block.remove {
                    let offset = item.position() as isize - self.start_old;
                    if offset >= 0 && (offset as usize) < outlist.len() {
                        let line = &mut outlist[offset as usize];
                        if !line.is_empty() {
                            line.replace_range(0..1, &block.op().to_string());
                        }
                    }
                }
                if last && Some(*index) == last_block && old_missing {
                    outlist.push("\\ No newline at end of file".to_string());
                }
            }
            out.push_str(&outlist.join("\n"));
            out.push('\n');
        }

        out.push_str(&format!("--- {new_range} ----\n"));
        let inserts: Vec<(usize, &HunkBlock<String>)> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| !block.insert.is_empty())
            .collect();
        if !inserts.is_empty() {
            let mut outlist: Vec<String> =
                slice_lines(&self.data_new, self.start_new, self.end_new)
                    .iter()
                    .map(|line| format!("  {}", chomp(line)))
                    .collect();
            let last_block = inserts.last().map(|(index, _)| *index);
            for (index, block) in &inserts {
                for item in &block.insert {
                    let offset = item.position() as isize - self.start_new;
                    if offset >= 0 && (offset as usize) < outlist.len() {
                        let line = &mut outlist[offset as usize];
                        if !line.is_empty() {
                            line.replace_range(0..1, &block.op().to_string());
                        }
                    }
                }
                if last && Some(*index) == last_block && new_missing {
                    outlist.push("\\ No newline at end of file".to_string());
                }
            }
            out.push_str(&outlist.join("\n"));
        }
        out
    }
}

/// Render a diff between line arrays, like `Diff::LCS::Hunk.diff`.
pub fn diff_lines(
    old_lines: &[String],
    new_lines: &[String],
    format: DiffFormat,
    context: usize,
) -> String {
    let old_lines = if old_lines.len() == 1 && old_lines[0].is_empty() {
        &[][..]
    } else {
        old_lines
    };
    let new_lines = if new_lines.len() == 1 && new_lines[0].is_empty() {
        &[][..]
    } else {
        new_lines
    };
    let hunks = Hunk::from_diff(old_lines, new_lines, context);
    let mut out = String::new();
    let last_index = hunks.len().saturating_sub(1);
    for (index, hunk) in hunks.iter().enumerate() {
        out.push_str(&hunk.render(format, index == last_index));
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

/// Render a diff between two texts in the requested format.
pub fn format_diff(old: &str, new: &str, format: DiffFormat, context: usize) -> String {
    diff_lines(&lines_of(old), &lines_of(new), format, context)
}

/// Unified diff with the given number of context lines.
pub fn unified_diff(old: &str, new: &str, context: usize) -> String {
    format_diff(old, new, DiffFormat::Unified, context)
}

/// Context diff with the given number of context lines.
pub fn context_diff(old: &str, new: &str, context: usize) -> String {
    format_diff(old, new, DiffFormat::Context, context)
}

/// Old-style (normal) diff. Context does not change this format.
pub fn old_diff(old: &str, new: &str, context: usize) -> String {
    format_diff(old, new, DiffFormat::Old, context)
}

impl Hunk {
    /// Convenience wrapper around [`diff_lines`] for line arrays.
    pub fn diff_lines(
        old_lines: &[String],
        new_lines: &[String],
        format: DiffFormat,
        context: usize,
    ) -> String {
        diff_lines(old_lines, new_lines, format, context)
    }

    /// Ruby-compatible class helper: render already-split line arrays.
    pub fn diff(
        old_lines: &[String],
        new_lines: &[String],
        format: DiffFormat,
        context: usize,
    ) -> String {
        diff_lines(old_lines, new_lines, format, context)
    }
}
