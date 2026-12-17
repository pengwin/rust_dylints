//! Lint declarations.

dylint_linting::declare_lint! {
    /// ### What it does
    /// Rejects tests which are not written with one of the `test_macros` (`rstest` by default):
    /// a hand-written `#[test]`, or a runtime test macro such as `#[tokio::test]` on its own.
    /// `#[rstest]` above the runtime macro is accepted.
    ///
    /// ### Why is this bad?
    /// Tests use `#[rstest]` so that setup comes from fixtures and variants from cases.
    /// Run with `--all-targets`: test code is only compiled for test targets.
    pub TESTING_PLAIN_TEST,
    Warn,
    "plain #[test] instead of #[rstest]"
}

dylint_linting::declare_lint! {
    /// ### What it does
    /// Rejects helper functions in test code which are not tests or `#[fixture]`s, including
    /// associated functions of an inherent `impl` which take no `self` and do not return their
    /// own type (a constructor of a test double stays).
    pub TESTING_HELPER_FN,
    Warn,
    "test helper function instead of a #[fixture]"
}

dylint_linting::declare_lint! {
    /// ### What it does
    /// Rejects `let` bindings which construct test data inside an rstest test body, also when a
    /// runtime test macro wraps that body. An empty collection (`Vec::new()`, `collector_types`)
    /// is not test data: the test fills it with what it observes.
    pub TESTING_INLINE_ARRANGE,
    Warn,
    "test data built inline instead of through a #[fixture]"
}
