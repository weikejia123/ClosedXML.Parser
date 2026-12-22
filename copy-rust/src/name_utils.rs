//! Sheet-name quoting and validation, ported from upstream `NameUtils`.
//!
//! The upstream project uses two 65536-bit `BitArray` masks generated from
//! Excel observations (`ident-sheet-first.txt`, `ident-sheet-next.txt`).  The
//! masks in `name_quotes.rs` are produced by `tools/build_generated.py` and
//! validated against the masks embedded in the upstream C# source.

use crate::name_quotes::{QUOTE_FIRST, QUOTE_NEXT};

const INVALID_SHEET_CHARS: [char; 7] = ['*', '/', ':', '?', '[', '\\', ']'];

#[inline]
fn bit(mask: &[u32; 2048], code_point: u32) -> bool {
    let word = (code_point / 32) as usize;
    let offset = code_point % 32;
    mask[word] & (1u32 << offset) != 0
}

/// Should a sheet name be quoted in a formula?
///
/// Astral-plane code points are always treated as requiring quotes, matching
/// the upstream heuristic.  An empty name is treated as requiring quotes;
/// upstream throws `ArgumentException` instead, but the parser never passes an
/// empty name.
pub fn should_quote(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if first as u32 > 0xFFFF {
        return true;
    }
    if bit(&QUOTE_FIRST, first as u32) {
        return true;
    }
    for ch in chars {
        let cp = ch as u32;
        if cp > 0xFFFF {
            return true;
        }
        if bit(&QUOTE_NEXT, cp) {
            return true;
        }
    }
    false
}

/// Excel sheet names are at most 31 characters and cannot contain `* / : ? [ \ ]`.
pub fn is_sheet_name_valid(sheet_name: &str) -> bool {
    let len = sheet_name.chars().count();
    if len == 0 || len > 31 {
        return false;
    }
    !sheet_name.chars().any(|c| INVALID_SHEET_CHARS.contains(&c))
}

/// Defined-name validity (internal upstream helper; kept public for completeness).
pub fn is_name_valid(name: &str) -> bool {
    let len = name.chars().count();
    if len < 1 || len > 255 {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if first != '_' && !first.is_alphabetic() {
        return false;
    }
    chars.all(|c| c.is_alphabetic())
}

/// Render a sheet name, quoting and escaping ticks when required.
pub fn quote_sheet_name(name: &str) -> String {
    if should_quote(name) {
        let escaped = escape_ticks(name);
        return format!("'{}'", escaped);
    }
    name.to_string()
}

pub fn escape_ticks(name: &str) -> String {
    name.replace('\'', "''")
}

/// Append a sheet reference (`Sheet!`) or `#REF!` when the sheet is missing.
pub fn append_sheet_reference(out: &mut String, sheet: Option<&str>) {
    match sheet {
        None => out.push_str("#REF!"),
        Some(s) => {
            out.push_str(&quote_sheet_name(s));
            out.push('!');
        }
    }
}

/// Append an external sheet reference (`[3]Sheet!`), quoting when required.
pub fn append_external_sheet_reference(out: &mut String, workbook_index: i32, sheet: &str) {
    if should_quote(sheet) {
        out.push('\'');
        out.push('[');
        out.push_str(&workbook_index.to_string());
        out.push(']');
        out.push_str(&escape_ticks(sheet));
        out.push('\'');
        out.push('!');
    } else {
        out.push('[');
        out.push_str(&workbook_index.to_string());
        out.push(']');
        out.push_str(sheet);
        out.push('!');
    }
}
