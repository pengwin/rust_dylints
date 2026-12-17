//! An integration test file is the root of its test crate and holds the tests themselves.

use rstest::rstest;

#[rstest]
#[case(1, 2)]
#[case(3, 6)]
fn doubles(#[case] input: u32, #[case] expected: u32) {
    assert_eq!(fixture_good::checks::double(input), expected);
}
