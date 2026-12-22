//! Heap-allocation probe (development/reporting tool).
//!
//! Run with `cargo bench --bench memory`.
//! Measures allocator-level current/peak bytes while parsing the Enron corpus.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use closedxml_parser::parser::parse_a1_default;

struct CountingAlloc;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            let now = CURRENT.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
        System.dealloc(ptr, layout);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = System.realloc(ptr, layout, new_size);
        if !new_ptr.is_null() {
            if new_size >= layout.size() {
                let delta = new_size - layout.size();
                let now = CURRENT.fetch_add(delta, Ordering::Relaxed) + delta;
                PEAK.fetch_max(now, Ordering::Relaxed);
            } else {
                CURRENT.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

fn read_formulas(relative: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {}", relative, e))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn main() {
    println!("closedxml-parser memory probe");
    println!("note: allocator high-water mark, not process RSS");

    let formulas = read_formulas("fixtures/formulas/enron-formulas.txt");
    let baseline = CURRENT.load(Ordering::Relaxed);
    let start = Instant::now();
    for formula in &formulas {
        let node = parse_a1_default(formula).ok();
        drop(node);
    }
    let elapsed = start.elapsed();
    let peak = PEAK.load(Ordering::Relaxed);
    println!(
        "enron: {} formulas, peak allocated bytes = {}, baseline = {}, elapsed = {:.3} ms",
        formulas.len(),
        peak,
        baseline,
        elapsed.as_secs_f64() * 1000.0
    );

    let mut formula = String::from("1");
    for _ in 0..20_000 {
        formula.push_str("+1");
    }
    let before = CURRENT.load(Ordering::Relaxed);
    let node = parse_a1_default(&formula).ok();
    let during = CURRENT.load(Ordering::Relaxed);
    drop(node);
    let after = CURRENT.load(Ordering::Relaxed);
    println!(
        "long formula: before={} during={} after={}",
        before, during, after
    );
}
