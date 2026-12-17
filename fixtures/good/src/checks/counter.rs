/// A public type narrows its own members: exports in `mod.rs` cannot do that.
pub struct Counter {
    pub(crate) count: u32,
}

impl Counter {
    pub(crate) const fn new() -> Self {
        Self { count: 0 }
    }

    pub(super) const fn bump(&mut self) {
        self.count += 1;
    }

    /// The count so far.
    pub const fn count(&self) -> u32 {
        self.count
    }
}
