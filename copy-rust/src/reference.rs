//! Reference models: row/column endpoints, areas and structured references.
//!
//! These mirror the upstream `RowCol`, `ReferenceArea` and
//! `StructuredReferenceArea` types.  Coordinates are 1-based; relative
//! axes may be negative in R1C1 notation.

use crate::error::{ErrorCode, ReferenceError};

pub const MIN_ROW: i32 = 1;
pub const MAX_ROW: i32 = 1_048_576;
pub const MIN_COL: i32 = 1;
pub const MAX_COL: i32 = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceAxisType {
    Relative,
    Absolute,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceStyle {
    A1,
    R1C1,
}

/// One endpoint of a reference: a cell, an entire row or an entire column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RowCol {
    pub row_type: ReferenceAxisType,
    pub row_value: i32,
    pub column_type: ReferenceAxisType,
    pub column_value: i32,
    pub style: ReferenceStyle,
}

impl Default for RowCol {
    fn default() -> Self {
        Self {
            row_type: ReferenceAxisType::Relative,
            row_value: 1,
            column_type: ReferenceAxisType::Relative,
            column_value: 1,
            style: ReferenceStyle::A1,
        }
    }
}

impl RowCol {
    pub fn new(
        row_type: ReferenceAxisType,
        row_value: i32,
        column_type: ReferenceAxisType,
        column_value: i32,
        style: ReferenceStyle,
    ) -> Result<Self, ReferenceError> {
        if row_type == ReferenceAxisType::None && column_type == ReferenceAxisType::None {
            return Err(ReferenceError::new(
                "At least one of axis must be non-none.",
            ));
        }
        if row_type == ReferenceAxisType::None && row_value != 0 {
            return Err(ReferenceError::new(
                "Value for `None` type must be zero (row).",
            ));
        }
        if column_type == ReferenceAxisType::None && column_value != 0 {
            return Err(ReferenceError::new(
                "Value for `None` type must be zero (column).",
            ));
        }
        Ok(Self {
            row_type,
            row_value,
            column_type,
            column_value,
            style,
        })
    }

    /// Relative cell (both axes relative).
    pub fn cell(row: i32, column: i32, style: ReferenceStyle) -> Self {
        Self {
            row_type: ReferenceAxisType::Relative,
            row_value: row,
            column_type: ReferenceAxisType::Relative,
            column_value: column,
            style,
        }
    }

    /// Cell with explicit absolute flags.
    pub fn cell_axes(
        row_abs: bool,
        row: i32,
        col_abs: bool,
        column: i32,
        style: ReferenceStyle,
    ) -> Self {
        Self {
            row_type: axis(row_abs),
            row_value: row,
            column_type: axis(col_abs),
            column_value: column,
            style,
        }
    }

    /// Row span endpoint.
    pub fn row_endpoint(row_abs: bool, row: i32, style: ReferenceStyle) -> Self {
        Self {
            row_type: axis(row_abs),
            row_value: row,
            column_type: ReferenceAxisType::None,
            column_value: 0,
            style,
        }
    }

    /// Column span endpoint.
    pub fn column_endpoint(col_abs: bool, column: i32, style: ReferenceStyle) -> Self {
        Self {
            row_type: ReferenceAxisType::None,
            row_value: 0,
            column_type: axis(col_abs),
            column_value: column,
            style,
        }
    }

    pub fn is_a1(&self) -> bool {
        self.style == ReferenceStyle::A1
    }

    pub fn is_r1c1(&self) -> bool {
        self.style == ReferenceStyle::R1C1
    }

    pub fn is_row(&self) -> bool {
        self.column_type == ReferenceAxisType::None
    }

    pub fn is_column(&self) -> bool {
        self.row_type == ReferenceAxisType::None
    }

    pub fn to_r1c1(self, anchor_row: i32, anchor_col: i32) -> Result<RowCol, ReferenceError> {
        validate_anchor(anchor_row, anchor_col)?;
        if self.is_r1c1() {
            return Ok(self);
        }
        let row = convert_axis_r1c1(self.row_type, self.row_value, anchor_row);
        let col = convert_axis_r1c1(self.column_type, self.column_value, anchor_col);
        Ok(Self {
            row_type: self.row_type,
            row_value: row,
            column_type: self.column_type,
            column_value: col,
            style: ReferenceStyle::R1C1,
        })
    }

    pub fn to_a1(self, anchor_row: i32, anchor_col: i32) -> Result<RowCol, ReferenceError> {
        validate_anchor(anchor_row, anchor_col)?;
        let (mut row, mut col) = self.to_a1_positions(anchor_row, anchor_col);
        if self.row_type == ReferenceAxisType::Relative {
            if row < MIN_ROW {
                row += MAX_ROW;
            }
            if row > MAX_ROW {
                row -= MAX_ROW;
            }
        }
        if self.column_type == ReferenceAxisType::Relative {
            if col < MIN_COL {
                col += MAX_COL;
            }
            if col > MAX_COL {
                col -= MAX_COL;
            }
        }
        Ok(Self {
            row_type: self.row_type,
            row_value: row,
            column_type: self.column_type,
            column_value: col,
            style: ReferenceStyle::A1,
        })
    }

    /// Convert R1C1 to A1, returning `None` when a relative coordinate falls
    /// outside the worksheet.  (The converter uses this variant.)
    pub fn to_a1_or_error(self, anchor_row: i32, anchor_col: i32) -> Option<RowCol> {
        if !valid_anchor(anchor_row, anchor_col) {
            return None;
        }
        let (row, col) = self.to_a1_positions(anchor_row, anchor_col);
        if self.row_type == ReferenceAxisType::Relative && (row < MIN_ROW || row > MAX_ROW) {
            return None;
        }
        if self.column_type == ReferenceAxisType::Relative && (col < MIN_COL || col > MAX_COL) {
            return None;
        }
        Some(Self {
            row_type: self.row_type,
            row_value: row,
            column_type: self.column_type,
            column_value: col,
            style: ReferenceStyle::A1,
        })
    }

    fn to_a1_positions(&self, anchor_row: i32, anchor_col: i32) -> (i32, i32) {
        if self.is_a1() {
            return (self.row_value, self.column_value);
        }
        (
            convert_axis_a1(self.row_type, self.row_value, anchor_row),
            convert_axis_a1(self.column_type, self.column_value, anchor_col),
        )
    }

    pub fn display_a1(&self) -> String {
        let mut out = String::new();
        match self.column_type {
            ReferenceAxisType::Absolute => {
                out.push('$');
                out.push_str(&column_letters(self.column_value));
            }
            ReferenceAxisType::Relative => out.push_str(&column_letters(self.column_value)),
            ReferenceAxisType::None => {}
        }
        match self.row_type {
            ReferenceAxisType::Absolute => {
                out.push('$');
                out.push_str(&self.row_value.to_string());
            }
            ReferenceAxisType::Relative => out.push_str(&self.row_value.to_string()),
            ReferenceAxisType::None => {}
        }
        out
    }

    pub fn display_r1c1(&self) -> String {
        let mut out = String::new();
        append_r1c1_axis(&mut out, 'R', self.row_type, self.row_value);
        append_r1c1_axis(&mut out, 'C', self.column_type, self.column_value);
        out
    }

    pub fn display(&self, style: ReferenceStyle) -> String {
        match style {
            ReferenceStyle::A1 => self.display_a1(),
            ReferenceStyle::R1C1 => self.display_r1c1(),
        }
    }
}

fn axis(abs: bool) -> ReferenceAxisType {
    if abs {
        ReferenceAxisType::Absolute
    } else {
        ReferenceAxisType::Relative
    }
}

fn column_letters(column_index: i32) -> String {
    let mut idx = column_index;
    let mut out = String::new();
    loop {
        idx -= 1;
        let rem = idx % 26;
        idx -= rem;
        idx /= 26;
        out.insert(0, (b'A' + rem as u8) as char);
        if idx <= 0 {
            break;
        }
    }
    out
}

fn append_r1c1_axis(out: &mut String, axis_char: char, ty: ReferenceAxisType, value: i32) {
    match ty {
        ReferenceAxisType::Absolute => {
            out.push(axis_char);
            out.push_str(&value.to_string());
        }
        ReferenceAxisType::Relative if value != 0 => {
            out.push(axis_char);
            out.push('[');
            out.push_str(&value.to_string());
            out.push(']');
        }
        ReferenceAxisType::Relative => out.push(axis_char),
        ReferenceAxisType::None => {}
    }
}

fn convert_axis_r1c1(ty: ReferenceAxisType, value: i32, anchor: i32) -> i32 {
    match ty {
        ReferenceAxisType::Relative => value - anchor,
        ReferenceAxisType::Absolute => value,
        ReferenceAxisType::None => 0,
    }
}

fn convert_axis_a1(ty: ReferenceAxisType, value: i32, anchor: i32) -> i32 {
    match ty {
        ReferenceAxisType::Relative => value + anchor,
        ReferenceAxisType::Absolute => value,
        ReferenceAxisType::None => 0,
    }
}

fn valid_anchor(row: i32, col: i32) -> bool {
    (MIN_ROW..=MAX_ROW).contains(&row) && (MIN_COL..=MAX_COL).contains(&col)
}

fn validate_anchor(row: i32, col: i32) -> Result<(), ReferenceError> {
    if !valid_anchor(row, col) {
        return Err(ReferenceError::with_code(
            ErrorCode::ReferenceOutOfRange,
            "Row or column anchor is outside the worksheet.",
        ));
    }
    Ok(())
}

/// An area: first and second corners (or the same cell twice).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReferenceArea {
    pub first: RowCol,
    pub second: RowCol,
}

impl ReferenceArea {
    pub fn new(first: RowCol, second: RowCol) -> Result<Self, ReferenceError> {
        if first.is_a1() != second.is_a1() {
            return Err(ReferenceError::new(
                "Both RowCol values must use the same semantic.",
            ));
        }
        Ok(Self { first, second })
    }

    pub fn single(row_col: RowCol) -> Self {
        Self {
            first: row_col,
            second: row_col,
        }
    }

    pub fn style(&self) -> ReferenceStyle {
        self.first.style
    }

    pub fn is_row_span(&self) -> bool {
        self.first.is_row() && self.second.is_row()
    }

    pub fn is_col_span(&self) -> bool {
        self.first.is_column() && self.second.is_column()
    }

    pub fn display_a1(&self) -> String {
        let mut out = String::new();
        self.append_a1(&mut out);
        out
    }

    pub fn display_r1c1(&self) -> String {
        let mut out = String::new();
        self.append_r1c1(&mut out);
        out
    }

    pub fn display(&self, style: ReferenceStyle) -> String {
        match style {
            ReferenceStyle::A1 => self.display_a1(),
            ReferenceStyle::R1C1 => self.display_r1c1(),
        }
    }

    fn append_a1(&self, out: &mut String) {
        if self.first == self.second && !self.is_col_span() && !self.is_row_span() {
            out.push_str(&self.first.display_a1());
            return;
        }
        out.push_str(&self.first.display_a1());
        out.push(':');
        out.push_str(&self.second.display_a1());
    }

    fn append_r1c1(&self, out: &mut String) {
        out.push_str(&self.first.display_r1c1());
        if self.first != self.second {
            out.push(':');
            out.push_str(&self.second.display_r1c1());
        }
    }

    pub fn to_r1c1(
        self,
        anchor_row: i32,
        anchor_col: i32,
    ) -> Result<ReferenceArea, ReferenceError> {
        let first = self.first.to_r1c1(anchor_row, anchor_col)?;
        if self.first != self.second {
            let second = self.second.to_r1c1(anchor_row, anchor_col)?;
            ReferenceArea::new(first, second)
        } else {
            Ok(ReferenceArea::single(first))
        }
    }

    pub fn to_a1_or_error(self, anchor_row: i32, anchor_col: i32) -> Option<ReferenceArea> {
        let first = self.first.to_a1_or_error(anchor_row, anchor_col)?;
        let second = if self.first != self.second {
            self.second.to_a1_or_error(anchor_row, anchor_col)?
        } else {
            first
        };
        Some(ReferenceArea { first, second })
    }
}

/// Structured reference item specifier (`#All`, `#Data`, `#Headers`,
/// `#Totals`, `#This Row`), represented as flags like the upstream enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StructuredReferenceArea(pub u8);

impl StructuredReferenceArea {
    pub const NONE: Self = Self(0);
    pub const DATA: Self = Self(1 << 1);
    pub const HEADERS: Self = Self(1 << 2);
    pub const TOTALS: Self = Self(1 << 3);
    pub const ALL: Self = Self((1 << 1) | (1 << 2) | (1 << 3));
    pub const THIS_ROW: Self = Self(1 << 4);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    /// Display used by `AstNode::display` (upstream `StructuredReferenceAreaExtensions`).
    pub fn display_string(self) -> String {
        match self {
            Self::NONE => String::new(),
            Self::DATA => "[#Data]".to_string(),
            Self::HEADERS => "[#Headers]".to_string(),
            Self::TOTALS => "[#Totals]".to_string(),
            Self::ALL => "[#All]".to_string(),
            Self::THIS_ROW => "[#This Row]".to_string(),
            v if v == Self::HEADERS.union(Self::DATA) => "[#Headers], [#Data]".to_string(),
            v if v == Self::DATA.union(Self::TOTALS) => "[#Data], [#Totals]".to_string(),
            _ => format!("unsupported structured area {}", self.0),
        }
    }
}
