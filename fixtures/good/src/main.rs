//! Binary whose `main` only delegates, under a macro which rewrites its body.

#[fixture_macros::entry]
fn main() {
    fixture_good::allowed_in_root();
}
