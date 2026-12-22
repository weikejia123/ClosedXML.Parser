//! Byte-offset / UTF-16 / line-column mapping for formulas.
//!
//! The AST and token ranges are UTF-8 byte offsets (the natural Rust string
//! index).  C#, Excel and many consumers use UTF-16 code-unit offsets.  The
//! two are identical for ASCII formulas but diverge for any non-BMP character.
//! This module provides an explicit, tested conversion boundary instead of
//! letting consumers silently mix the two coordinate systems.

/// A source position in both coordinate systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePosition {
    /// UTF-8 byte offset in the formula.
    pub byte: usize,
    /// UTF-16 code-unit offset in the formula.
    pub utf16: usize,
    /// 1-based line number.
    pub line: usize,
    /// UTF-16 code units from the start of the line.
    pub column_utf16: usize,
    /// UTF-8 bytes from the start of the line.
    pub column_bytes: usize,
}

/// Maps UTF-8 byte offsets to UTF-16 offsets and line/column positions.
#[derive(Debug, Clone)]
pub struct PositionMapper {
    formula: String,
    /// (byte offset, cumulative UTF-16 offset) at every char boundary.
    boundaries: Vec<(usize, usize)>,
    /// Byte offsets of line starts.
    line_starts: Vec<usize>,
}

impl PositionMapper {
    pub fn new(formula: &str) -> Self {
        let mut boundaries = Vec::with_capacity(formula.chars().count() + 1);
        let mut byte = 0usize;
        let mut utf16 = 0usize;
        boundaries.push((0, 0));
        for ch in formula.chars() {
            byte += ch.len_utf8();
            utf16 += ch.len_utf16();
            boundaries.push((byte, utf16));
        }

        let mut line_starts = vec![0usize];
        for (idx, ch) in formula.char_indices() {
            if ch == '\n' {
                line_starts.push(idx + 1);
            }
        }

        Self {
            formula: formula.to_string(),
            boundaries,
            line_starts,
        }
    }

    pub fn formula(&self) -> &str {
        &self.formula
    }

    pub fn utf16_len(&self) -> usize {
        self.boundaries.last().map(|(_, u)| *u).unwrap_or(0)
    }

    /// Convert a UTF-8 byte offset to a UTF-16 offset.  Returns `None` if the
    /// byte offset is not on a character boundary or is past the formula end.
    pub fn to_utf16(&self, byte: usize) -> Option<usize> {
        let idx = self
            .boundaries
            .binary_search_by_key(&byte, |(b, _)| *b)
            .ok()?;
        Some(self.boundaries[idx].1)
    }

    /// Convert a UTF-16 offset to a UTF-8 byte offset.  Returns `None` if the
    /// offset falls inside a surrogate pair or is past the formula end.
    pub fn to_byte(&self, utf16: usize) -> Option<usize> {
        let idx = self
            .boundaries
            .binary_search_by_key(&utf16, |(_, u)| *u)
            .ok()?;
        Some(self.boundaries[idx].0)
    }

    pub fn position(&self, byte: usize) -> Option<SourcePosition> {
        if byte > self.formula.len() {
            return None;
        }
        let utf16 = self.to_utf16(byte)?;
        let line_idx = self
            .line_starts
            .partition_point(|start| *start <= byte)
            .saturating_sub(1);
        let line_start = self.line_starts[line_idx];
        let line_utf16 = self.to_utf16(line_start)?;
        Some(SourcePosition {
            byte,
            utf16,
            line: line_idx + 1,
            column_utf16: utf16 - line_utf16,
            column_bytes: byte - line_start,
        })
    }

    /// Map a byte range to UTF-16.  Both endpoints must be char boundaries.
    pub fn range_to_utf16(&self, start: usize, end: usize) -> Option<(usize, usize)> {
        Some((self.to_utf16(start)?, self.to_utf16(end)?))
    }
}
