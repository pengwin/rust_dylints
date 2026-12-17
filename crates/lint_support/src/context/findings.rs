use std::cell::RefCell;

use rustc_ast::{Item, ItemKind, ModKind};
use rustc_lint::{EarlyContext, Lint, LintContext};
use rustc_span::Span;

struct Finding {
    lint: &'static Lint,
    span: Span,
    message: String,
}

/// The lints the crate-wide checks found, kept until the compiler visits the node they belong to.
///
/// A lint reported from `check_crate` only sees the lint levels of the crate root, so an
/// `#[allow(..)]` on an item would be ignored. Reporting from the `*_post` hooks of the pass,
/// innermost node first, makes item, module and file level attributes work.
#[derive(Default)]
pub struct Findings {
    pending: RefCell<Vec<Finding>>,
}

impl Findings {
    /// Keep a lint for the node which contains the span.
    pub fn record(&self, lint: &'static Lint, span: Span, message: String) {
        self.pending.borrow_mut().push(Finding {
            lint,
            span,
            message,
        });
    }

    /// Report what lies in an item; for `mod name;` that includes the file of the module.
    ///
    /// Call from `check_item_post`. An empty span marks a whole file, so only the module
    /// declaration which loads that file takes it.
    pub fn emit_in_item(&self, cx: &EarlyContext<'_>, item: &Item) {
        let file = match &item.kind {
            ItemKind::Mod(_, _, ModKind::Loaded(_, _, spans)) => Some(spans.inner_span),
            _ => None,
        };
        self.emit_where(cx, |span| {
            file.is_some_and(|file| file.contains(span))
                || (!span.is_empty() && item.span.contains(span))
        });
    }

    /// Report what lies in a span. Call from `check_impl_item_post` and `check_trait_item_post`.
    pub fn emit_in_span(&self, cx: &EarlyContext<'_>, outer: Span) {
        self.emit_where(cx, |span| !span.is_empty() && outer.contains(span));
    }

    /// Report everything left: what belongs to the crate root. Call from `check_crate_post`.
    pub fn emit_rest(&self, cx: &EarlyContext<'_>) {
        self.emit_where(cx, |_| true);
    }

    fn emit_where(&self, cx: &EarlyContext<'_>, belongs: impl Fn(Span) -> bool) {
        let (emitted, kept): (Vec<_>, Vec<_>) = self
            .pending
            .take()
            .into_iter()
            .partition(|finding| belongs(finding.span));
        self.pending.replace(kept);
        for finding in emitted {
            cx.emit_span_lint(
                finding.lint,
                finding.span,
                rustc_errors::DiagDecorator(|diag| {
                    diag.primary_message(finding.message);
                }),
            );
        }
    }
}
