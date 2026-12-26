//! How many samples a benchmark function takes, shared by the throughput benchmarks.
//!
//! A function over a few small documents takes Criterion's default of 100 samples. One pass
//! over the whole corpus takes about a second, and 100 of them would take minutes for no
//! better an estimate, so a slow function takes fewer, down to Criterion's minimum of 10.
use std::time::{Duration, Instant};

use criterion::measurement::Measurement;
use criterion::BenchmarkGroup;

/// The time the samples of one function should fit in.
const BUDGET: Duration = Duration::from_secs(5);

/// The numbers of samples a function may take, the most first.
const SAMPLES: [usize; 4] = [100, 50, 20, 10];

/// The most samples of [`SAMPLES`] that fit in [`BUDGET`] when one call takes `pass`, and the
/// fewest of them when none fits: 100 for a call of up to 50 ms, 50 up to 100 ms, 20 up to
/// 250 ms, and 10 for a slower one.
fn samples_for(pass: Duration) -> usize {
    SAMPLES
        .into_iter()
        .find(|&samples| pass.saturating_mul(samples as u32) <= BUDGET)
        .unwrap_or(SAMPLES[SAMPLES.len() - 1])
}

/// Measures `routine` as the function `name` of `group`.
///
/// One call of `routine` is timed first, and the function takes the number of samples that
/// [`samples_for`] gives for that time.
pub fn bench<M: Measurement>(
    group: &mut BenchmarkGroup<'_, M>,
    name: &str,
    mut routine: impl FnMut(),
) {
    let start = Instant::now();
    routine();
    group.sample_size(samples_for(start.elapsed()));
    group.bench_function(name, |bencher| bencher.iter(&mut routine));
}
