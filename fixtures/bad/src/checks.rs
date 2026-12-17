//! Production code with tests which break the test style.

/// Doubles a number.
pub fn double(x: u32) -> u32 {
    x * 2
}

/// Pair of numbers.
pub struct Pair {
    pub left: u32,
    pub right: u32,
}

/// Not a public type: plain `pub` members are already hidden with it.
struct Hidden {
    pub(crate) value: u32,
}

impl Hidden {
    pub(crate) const fn value(&self) -> u32 {
        self.value
    }
}

/// Restricted visibility on an item is still rejected next to a public type.
pub(crate) const fn hidden_value() -> u32 {
    Hidden { value: 1 }.value()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Pair, double};

    fn helper() -> u32 {
        2
    }

    /// A helper function dressed up as an associated function.
    struct Scenario;

    impl Scenario {
        fn answer() -> u32 {
            2
        }
    }

    /// A runtime test macro alone is a plain test.
    #[fixture_macros::wrapped_test]
    fn runtime_macro_alone() {
        assert_eq!(Scenario::answer(), 2);
    }

    /// The arrange check follows the function through the runtime macro.
    #[rstest]
    #[fixture_macros::wrapped_test]
    fn inline_arrange_under_a_runtime_macro() {
        let pair = Pair { left: 2, right: 4 };
        assert_eq!(double(pair.left), pair.right);
    }

    #[test]
    fn plain_test() {
        assert_eq!(double(2), 4);
    }

    #[rstest]
    fn inline_arrange() {
        let pair = Pair { left: 1, right: 2 };
        assert_eq!(double(pair.left), pair.right);
        assert_eq!(helper(), 2);
    }
}
