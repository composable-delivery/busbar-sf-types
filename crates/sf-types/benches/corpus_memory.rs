//! Heap memory of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]) that parse strictly.
//!
//! Runs over all enabled metadata categories: pass `--features full,dyn-component` for the full
//! corpus, or a subset such as `--no-default-features --features permissions,dyn-component` for
//! fast single-feature measurement.
//!
//! The program measures with a global allocator that counts, so its numbers are exact and the
//! same on every run of one build: it takes no samples and reports no time. It prints an overall
//! summary table followed by a per-feature breakdown sorted descending by total XML bytes. Each
//! row in the summary table is one operation, applied to every document on its own:
//!
//! | Row | Operation |
//! |---|---|
//! | `document_tree` | [`Document::parse`]: the lossless tree |
//! | `parse_lenient` | [`parse_component`]: the scan for undeclared elements, then the typed parse |
//! | `parse_strict` | [`parse_component_strict`] |
//! | `write` | [`DynComponent::erased_to_metadata_xml`] of the parsed component |
//!
//! | Column | Meaning |
//! |---|---|
//! | `peak/byte` | the sum over the documents of the peak heap of the operation, divided by the bytes of the documents |
//! | `kept/byte` | the same for the heap the result still holds when the operation has returned |
//! | `allocs/doc` | allocations for one document, as a mean |
//! | `largest peak` | the largest peak of one document, with the bytes and path of that document |
//!
//! The peak of an operation is the most heap in use at one moment during it, above what was
//! in use before it. The text of the document is not counted: the caller holds it.
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::fs;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use serde::Serialize;

mod parsing_documents;

use parsing_documents::{load_latest, CorpusDocument};

/// The bytes in use, the most in use since the last [`Heap::start`], and the allocations made.
struct Heap {
    in_use: AtomicUsize,
    peak: AtomicUsize,
    allocations: AtomicUsize,
}

#[global_allocator]
static HEAP: Heap = Heap {
    in_use: AtomicUsize::new(0),
    peak: AtomicUsize::new(0),
    allocations: AtomicUsize::new(0),
};

impl Heap {
    fn grew(&self, bytes: usize) {
        let in_use = self.in_use.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak.fetch_max(in_use, Ordering::Relaxed);
        self.allocations.fetch_add(1, Ordering::Relaxed);
    }

    fn shrank(&self, bytes: usize) {
        self.in_use.fetch_sub(bytes, Ordering::Relaxed);
    }

    /// Starts a measurement: the peak is the bytes in use now.
    fn start(&self) -> Start {
        let in_use = self.in_use.load(Ordering::Relaxed);
        self.peak.store(in_use, Ordering::Relaxed);
        Start {
            in_use,
            allocations: self.allocations.load(Ordering::Relaxed),
        }
    }

    /// The heap used since `start`.
    fn since(&self, start: &Start) -> Used {
        Used {
            peak: self.peak.load(Ordering::Relaxed) - start.in_use,
            kept: self
                .in_use
                .load(Ordering::Relaxed)
                .saturating_sub(start.in_use),
            allocations: self.allocations.load(Ordering::Relaxed) - start.allocations,
        }
    }
}

// SAFETY: every method forwards its arguments unchanged to `System`, whose contract is the
// one this trait states, and returns what `System` returns. The counters are no part of the
// allocation.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::alloc` for `layout`.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            self.grew(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::dealloc`: `pointer` was
        // allocated by this allocator, which is `System`, with `layout`.
        unsafe { System.dealloc(pointer, layout) };
        self.shrank(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller upholds the contract of `GlobalAlloc::realloc`: `pointer` was
        // allocated by this allocator, which is `System`, with `layout`.
        let moved = unsafe { System.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            self.shrank(layout.size());
            self.grew(new_size);
        }
        moved
    }
}

/// The state of the heap when a measurement started.
struct Start {
    in_use: usize,
    allocations: usize,
}

/// The heap one operation used on one document.
#[derive(Clone, Copy)]
struct Used {
    /// The most bytes in use at one moment, above the bytes in use at the start.
    peak: usize,
    /// The bytes the result holds when the operation has returned.
    kept: usize,
    /// The allocations made.
    allocations: usize,
}

/// Measures `operation`, and drops its result after the measurement.
fn measure<T>(operation: impl FnOnce() -> T) -> Used {
    let start = HEAP.start();
    let result = black_box(operation());
    let used = HEAP.since(&start);
    drop(result);
    used
}

/// The sums of one operation over the documents of a corpus, and its largest peak.
struct Row<'a> {
    name: &'static str,
    peak: usize,
    kept: usize,
    allocations: usize,
    largest: Option<(usize, &'a CorpusDocument)>,
}

impl<'a> Row<'a> {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            peak: 0,
            kept: 0,
            allocations: 0,
            largest: None,
        }
    }

    fn add(&mut self, used: Used, document: &'a CorpusDocument) {
        self.peak += used.peak;
        self.kept += used.kept;
        self.allocations += used.allocations;
        if self.largest.is_none_or(|(peak, _)| used.peak > peak) {
            self.largest = Some((used.peak, document));
        }
    }

    fn report(&self, documents: usize, bytes: usize) -> OperationReport {
        let (largest, document) = self.largest.expect("a corpus has a document");
        OperationReport {
            operation: self.name,
            peak_bytes: self.peak,
            kept_bytes: self.kept,
            allocations: self.allocations,
            peak_per_byte: self.peak as f64 / bytes as f64,
            kept_per_byte: self.kept as f64 / bytes as f64,
            allocs_per_doc: self.allocations as f64 / documents as f64,
            largest_peak_bytes: largest,
            largest_doc_bytes: document.xml.len(),
            largest_doc_path: document.path.clone(),
        }
    }

    fn print(&self, documents: usize, bytes: usize) {
        let (largest, document) = self.largest.expect("a corpus has a document");
        println!(
            "{:<14} {:>9.2} {:>9.2} {:>10.1}   {} bytes for {} bytes of {}",
            self.name,
            self.peak as f64 / bytes as f64,
            self.kept as f64 / bytes as f64,
            self.allocations as f64 / documents as f64,
            largest,
            document.xml.len(),
            document.path,
        );
    }
}

#[derive(Serialize)]
struct MemoryReport {
    api_version: &'static str,
    documents: usize,
    bytes: usize,
    overall: Vec<OperationReport>,
    by_feature: Vec<FeatureReport>,
}

#[derive(Serialize)]
struct OperationReport {
    operation: &'static str,
    peak_bytes: usize,
    kept_bytes: usize,
    allocations: usize,
    peak_per_byte: f64,
    kept_per_byte: f64,
    allocs_per_doc: f64,
    largest_peak_bytes: usize,
    largest_doc_bytes: usize,
    largest_doc_path: String,
}

#[derive(Serialize)]
struct FeatureReport {
    feature: &'static str,
    documents: usize,
    bytes: usize,
    lenient: OperationReport,
    strict: OperationReport,
    write: OperationReport,
}

/// Per-feature heap accumulators collected during the corpus pass.
struct FeatureStats<'a> {
    docs: usize,
    bytes: usize,
    lenient: Row<'a>,
    strict: Row<'a>,
    write: Row<'a>,
}

impl<'a> FeatureStats<'a> {
    fn new() -> Self {
        Self {
            docs: 0,
            bytes: 0,
            lenient: Row::new("parse_lenient"),
            strict: Row::new("parse_strict"),
            write: Row::new("write"),
        }
    }
}

fn parsed(document: &CorpusDocument) -> Box<dyn DynComponent> {
    parse_component(&document.root, &document.xml).expect("a strictly parsed document parses")
}

fn main() {
    let (name, documents) = load_latest();
    let bytes: usize = documents.iter().map(|document| document.xml.len()).sum();
    let mut tree = Row::new("document_tree");
    let mut lenient = Row::new("parse_lenient");
    let mut strict = Row::new("parse_strict");
    let mut write = Row::new("write");
    let mut by_feature: BTreeMap<&'static str, FeatureStats<'_>> = BTreeMap::new();
    for document in &documents {
        let tree_used = measure(|| Document::parse(&document.xml));
        let lenient_used = measure(|| parse_component(&document.root, &document.xml));
        let strict_used = measure(|| parse_component_strict(&document.root, &document.xml));
        let component = parsed(document);
        let write_used = measure(|| component.erased_to_metadata_xml());

        tree.add(tree_used, document);
        lenient.add(lenient_used, document);
        strict.add(strict_used, document);
        write.add(write_used, document);

        let stats = by_feature
            .entry(component.descriptor().feature())
            .or_insert_with(FeatureStats::new);
        stats.docs += 1;
        stats.bytes += document.xml.len();
        stats.lenient.add(lenient_used, document);
        stats.strict.add(strict_used, document);
        stats.write.add(write_used, document);
    }
    println!("\n{name}: {} documents, {bytes} bytes", documents.len());
    println!(
        "{:<14} {:>9} {:>9} {:>10}   largest peak",
        "", "peak/byte", "kept/byte", "allocs/doc"
    );
    for row in [&tree, &lenient, &strict, &write] {
        row.print(documents.len(), bytes);
    }

    let mut features: Vec<(&'static str, FeatureStats<'_>)> = by_feature.into_iter().collect();
    features
        .sort_by(|(feat_a, a), (feat_b, b)| b.bytes.cmp(&a.bytes).then_with(|| feat_a.cmp(feat_b)));
    println!("\n{name} by feature (sorted by bytes):");
    println!(
        "{:<24} {:>5} {:>10} {:>14} {:>7} {:>10} {:>17} {:>12}   largest lenient peak",
        "feature",
        "docs",
        "bytes",
        "lenient peak/B",
        "kept/B",
        "allocs/doc",
        "strict allocs/doc",
        "write peak/B"
    );
    for (feature, stats) in &features {
        let (largest, document) = stats
            .lenient
            .largest
            .expect("a feature group has at least one document");
        println!(
            "{feature:<24} {:>5} {:>10} {:>14.2} {:>7.2} {:>10.1} {:>17.1} {:>12.2}   {} bytes for {} bytes of {}",
            stats.docs,
            stats.bytes,
            stats.lenient.peak as f64 / stats.bytes as f64,
            stats.lenient.kept as f64 / stats.bytes as f64,
            stats.lenient.allocations as f64 / stats.docs as f64,
            stats.strict.allocations as f64 / stats.docs as f64,
            stats.write.peak as f64 / stats.bytes as f64,
            largest,
            document.xml.len(),
            document.path,
        );
    }

    if let Some(output_path) = std::env::var_os("BENCH_JSON_OUT") {
        let report = MemoryReport {
            api_version: name,
            documents: documents.len(),
            bytes,
            overall: [&tree, &lenient, &strict, &write]
                .into_iter()
                .map(|row| row.report(documents.len(), bytes))
                .collect(),
            by_feature: features
                .iter()
                .map(|(feature, stats)| FeatureReport {
                    feature,
                    documents: stats.docs,
                    bytes: stats.bytes,
                    lenient: stats.lenient.report(stats.docs, stats.bytes),
                    strict: stats.strict.report(stats.docs, stats.bytes),
                    write: stats.write.report(stats.docs, stats.bytes),
                })
                .collect(),
        };
        let json = serde_json::to_string_pretty(&report).expect("memory report serializes to JSON");
        fs::write(&output_path, format!("{json}\n")).unwrap_or_else(|error| {
            panic!(
                "failed to write BENCH_JSON_OUT {}: {error}",
                output_path.to_string_lossy()
            )
        });
    }
}
