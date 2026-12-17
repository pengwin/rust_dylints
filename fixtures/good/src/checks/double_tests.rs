use rstest::{fixture, rstest};

use super::Counter;
use super::double::double;

/// A test double may have a constructor and methods.
struct Doubler {
    factor: u32,
}

impl Doubler {
    const fn new() -> Self {
        Self { factor: 2 }
    }

    const fn apply(&self, value: u32) -> u32 {
        value * self.factor
    }
}

#[fixture]
fn doubler() -> Doubler {
    Doubler::new()
}

#[fixture]
fn bumped() -> Counter {
    let mut counter = Counter::new();
    counter.bump();
    counter
}

#[rstest]
fn method_of_a_fixture_value(doubler: Doubler) {
    assert_eq!(doubler.apply(2), double(2));
}

#[rstest]
fn members_of_a_public_type(bumped: Counter) {
    assert_eq!(bumped.count(), 1);
}

/// rstest above a runtime test macro: the macro only runs what rstest generated.
#[rstest]
#[fixture_macros::wrapped_test]
fn rstest_over_a_runtime_macro(doubler: Doubler) {
    let doubled = doubler.apply(3);
    assert_eq!(doubled, 6);
}

#[rstest]
fn collects_results(doubler: Doubler) {
    let mut results = Vec::new();
    results.push(doubler.apply(1));
    results.push(doubler.apply(2));
    assert_eq!(results, vec![2, 4]);
}
