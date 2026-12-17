//! Production code with tests in the required style.

mod counter;
mod double;
#[cfg(test)]
mod double_tests;

pub use counter::Counter;
pub use double::double;
// Shared with the crate, not exported from it.
#[allow(unused_imports)]
pub(crate) use double::double as double_inside_the_crate;
