//! Rolex DFA table representation and lookup.
//!
//! The upstream project uses two generated C# `DfaEntry[]` tables.  This port
//! turns them into flat Rust arrays (one transition list, one packed-range
//! list, one accept-state list), which keeps compile time and memory low.

mod table_a1;
mod table_r1c1;

pub use table_a1::A1_DFA;
pub use table_r1c1::R1C1_DFA;

/// One transition of a DFA state.  `ranges_start`/`ranges_len` index into the
/// shared packed-range array; ranges are stored as `(first, last)` pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DfaTransition {
    pub ranges_start: u32,
    pub ranges_len: u16,
    pub dest: i16,
}

/// A DFA table produced by Rolex.
#[derive(Debug, Clone, Copy)]
pub struct DfaTable {
    pub accept: &'static [i16],
    pub transition_start: &'static [u32],
    pub transitions: &'static [DfaTransition],
    pub ranges: &'static [i32],
}

impl DfaTable {
    /// Number of DFA states.
    pub fn state_count(&self) -> usize {
        self.accept.len()
    }

    /// Accept symbol id for a state (`-1` means non-accepting).
    pub fn accept(&self, state: usize) -> i16 {
        self.accept[state]
    }

    /// Find the next state for a code point, or `None`.
    ///
    /// Packed ranges are sorted inside each transition entry, exactly like the
    /// upstream C# loop.  The loop breaks once a range's upper bound is greater
    /// than the code point, so it is semantically identical to the C# code.
    #[inline]
    pub fn next_state(&self, state: usize, code_point: u32) -> Option<usize> {
        let start = self.transition_start[state] as usize;
        let end = self.transition_start[state + 1] as usize;
        let cp = code_point as i32;
        for t in &self.transitions[start..end] {
            let rs = t.ranges_start as usize;
            let rl = t.ranges_len as usize;
            let mut i = 0;
            while i < rl {
                let first = self.ranges[rs + i];
                let last = self.ranges[rs + i + 1];
                if cp <= last {
                    if first <= cp {
                        return Some(t.dest as usize);
                    }
                    break;
                }
                i += 2;
            }
        }
        None
    }
}
