//! Cache-line padded atomic primitives preventing false sharing on multi-core CPUs.

use align_kit::CachePadded;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Cache-line padded `AtomicUsize` (`64B` on `x86_64`, `128B` on `aarch64`) backed by [`align_kit::CachePadded`].
///
/// Ensures the atomic integer occupies its own dedicated cache line, eliminating
/// false sharing and cache-line invalidation traffic between producer and consumer cores.
#[derive(Debug, Default)]
pub struct CachePaddedAtomicUsize {
    value: CachePadded<AtomicUsize>,
}

impl CachePaddedAtomicUsize {
    /// Creates a new cache-padded atomic usize with the given initial value.
    #[inline(always)]
    pub const fn new(val: usize) -> Self {
        Self {
            value: CachePadded::new(AtomicUsize::new(val)),
        }
    }

    /// Loads the value with the specified atomic memory ordering.
    #[inline(always)]
    pub fn load(&self, order: Ordering) -> usize {
        self.value.load(order)
    }

    /// Stores a new value with the specified atomic memory ordering.
    #[inline(always)]
    pub fn store(&self, val: usize, order: Ordering) {
        self.value.store(val, order);
    }
}
