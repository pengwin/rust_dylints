//! The early lint pass: every check runs once per crate, and what it finds is reported from the
//! node it belongs to, so that `#[allow(..)]` on an item, a module or a file applies.

use lint_support::{Source, is_exempt_package};
use rustc_ast::{AssocItem, Crate, Item};
use rustc_lint::{EarlyContext, EarlyLintPass};

use crate::checks::test_style::Tests;
use crate::driver::config::Config;
use crate::driver::lints::{TESTING_HELPER_FN, TESTING_INLINE_ARRANGE, TESTING_PLAIN_TEST};

/// Holds the configuration for the whole run.
pub struct RustTesting {
    config: Config,
    ignored: lint_support::IgnoredPaths,
    findings: lint_support::Findings,
}

impl RustTesting {
    pub fn new() -> Self {
        let config: Config = dylint_linting::config_or_default(env!("CARGO_PKG_NAME"));
        let ignored =
            lint_support::compile_ignored_paths(env!("CARGO_PKG_NAME"), &config.ignored_paths);
        Self {
            config,
            ignored,
            findings: lint_support::Findings::default(),
        }
    }
}

rustc_session::impl_lint_pass!(RustTesting => [
    TESTING_PLAIN_TEST,
    TESTING_HELPER_FN,
    TESTING_INLINE_ARRANGE,
]);

impl EarlyLintPass for RustTesting {
    fn check_crate(&mut self, cx: &EarlyContext<'_>, krate: &Crate) {
        if is_exempt_package(&self.config.exempt_packages) {
            return;
        }
        let source = Source::new(cx, &self.ignored, &self.findings);
        Tests::new(&source, &self.config).check_items(&krate.items, false);
    }

    fn check_item_post(&mut self, cx: &EarlyContext<'_>, item: &Item) {
        self.findings.emit_in_item(cx, item);
    }

    fn check_impl_item_post(&mut self, cx: &EarlyContext<'_>, item: &AssocItem) {
        self.findings.emit_in_span(cx, item.span);
    }

    fn check_trait_item_post(&mut self, cx: &EarlyContext<'_>, item: &AssocItem) {
        self.findings.emit_in_span(cx, item.span);
    }

    fn check_crate_post(&mut self, cx: &EarlyContext<'_>, _: &Crate) {
        self.findings.emit_rest(cx);
    }
}
