//! Counts of the work that lookups do, which the tests of the merge bound by a number instead of
//! by time. Outside a test nothing is counted.

/// What is counted.
#[derive(Clone, Copy)]
pub(super) enum Probe {
    /// A lookup of the namespace a prefix is bound to, or of the prefix bound to the XML Schema
    /// instance namespace.
    Lookup,
    /// A comparison made to find the binding in force at an element.
    Comparison,
    /// A byte of a start tag that was scanned for its attributes.
    TagByte,
}

#[cfg(test)]
thread_local! {
    static COUNTS: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new([0; 3]) };
}

/// Adds `amount` to the count of `probe` on this thread.
#[cfg(test)]
pub(super) fn count(probe: Probe, amount: usize) {
    COUNTS.with(|counts| {
        let mut all = counts.get();
        if let Some(slot) = all.get_mut(probe as usize) {
            *slot = slot.saturating_add(amount);
        }
        counts.set(all);
    });
}

/// Adds `amount` to the count of `probe`; outside a test this does nothing.
#[cfg(not(test))]
pub(super) fn count(_probe: Probe, _amount: usize) {}

/// Returns the count of `probe` on this thread and sets it to zero.
#[cfg(test)]
pub(super) fn take(probe: Probe) -> usize {
    COUNTS.with(|counts| {
        let mut all = counts.get();
        let taken = all.get_mut(probe as usize).map(std::mem::take);
        counts.set(all);
        taken.unwrap_or_default()
    })
}
