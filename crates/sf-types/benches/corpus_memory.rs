//! Heap memory of reading, parsing and writing the metadata documents, retrieved from one org
//! at three API versions, that parse strictly.
//!
//! The program measures with a global allocator that counts, so its numbers are exact and the
//! same on every run of one build: it takes no samples and reports no time. It prints one
//! table for each corpus. Each row is one operation, applied to every document on its own:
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
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};

mod parsing_documents;

use parsing_documents::{load, CorpusDocument, CORPORA};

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

fn parsed(document: &CorpusDocument) -> Box<dyn DynComponent> {
    parse_component(&document.root, &document.xml).expect("a strictly parsed document parses")
}

fn main() {
    for (name, directory) in CORPORA {
        let documents = load(name, directory);
        let bytes: usize = documents.iter().map(|document| document.xml.len()).sum();
        let mut tree = Row::new("document_tree");
        let mut lenient = Row::new("parse_lenient");
        let mut strict = Row::new("parse_strict");
        let mut write = Row::new("write");
        for document in &documents {
            tree.add(measure(|| Document::parse(&document.xml)), document);
            lenient.add(
                measure(|| parse_component(&document.root, &document.xml)),
                document,
            );
            strict.add(
                measure(|| parse_component_strict(&document.root, &document.xml)),
                document,
            );
            let component = parsed(document);
            write.add(measure(|| component.erased_to_metadata_xml()), document);
        }
        println!("\n{name}: {} documents, {bytes} bytes", documents.len());
        println!(
            "{:<14} {:>9} {:>9} {:>10}   largest peak",
            "", "peak/byte", "kept/byte", "allocs/doc"
        );
        for row in [&tree, &lenient, &strict, &write] {
            row.print(documents.len(), bytes);
        }
    }
}
