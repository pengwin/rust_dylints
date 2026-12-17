//! Fixture which violates every architecture rule once.
pub mod flat;
pub mod hybrid;
pub mod player;
pub mod scattered;
pub mod checks;
pub mod stub;

pub fn logic_in_root() {}

/// An allow on one item silences that item only: `logic_in_root` above still fires.
#[allow(layout_root_file_logic)]
pub fn allowed_in_root() {}

#[cfg(test)]
mod long_tests;
