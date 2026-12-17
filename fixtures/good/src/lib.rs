//! Fixture which follows every architecture rule.
pub mod checks;
pub mod ship;
pub mod stub;
pub mod api_generated;
pub mod generated;

/// Stays in the root file through an allow on this one item.
#[cfg_attr(dylint_lib = "rust_layout", allow(layout_root_file_logic))]
pub fn allowed_in_root() {}
