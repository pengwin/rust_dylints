//! An integration test file holds its tests, but the test style still applies to it.

#[test]
fn plain_integration_test() {
    assert_eq!(fixture_bad::checks::double(1), 2);
}
