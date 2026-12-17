//! Binary whose `main` does more than delegate, under a macro which rewrites its body.

#[fixture_macros::entry]
fn main() {
    fixture_bad::logic_in_root();
    fixture_bad::allowed_in_root();
}
