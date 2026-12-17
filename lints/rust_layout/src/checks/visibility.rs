//! Rejects restricted visibility outside test code, except on re-exports and on the members of
//! public types.

use std::collections::HashSet;

use lint_support::{Source, is_cfg_test};
use rustc_ast::visit::{Visitor, walk_item};
use rustc_ast::{Crate, Item, ItemKind, TyKind, Visibility as AstVisibility, VisibilityKind};
use rustc_span::Symbol;

use crate::driver::lints::LAYOUT_RESTRICTED_VISIBILITY;

/// Collects the names of the `pub` structs, enums and unions of a crate.
#[derive(Default)]
struct PublicTypes {
    names: HashSet<Symbol>,
}

impl<'ast> Visitor<'ast> for PublicTypes {
    fn visit_item(&mut self, item: &'ast Item) {
        if is_type(item)
            && matches!(item.vis.kind, VisibilityKind::Public)
            && let Some(ident) = item.kind.ident()
        {
            self.names.insert(ident.name);
        }
        walk_item(self, item);
    }
}

const fn is_type(item: &Item) -> bool {
    matches!(
        item.kind,
        ItemKind::Struct(..) | ItemKind::Enum(..) | ItemKind::Union(..)
    )
}

/// Walks every item once.
pub struct Visibility<'a, 'cx> {
    source: &'a Source<'a, 'cx>,
    public_types: HashSet<Symbol>,
    /// The item being walked may use restricted visibility: a re-export, or a `pub` type or an
    /// inherent `impl` of one, whose fields and methods `mod.rs` exports cannot narrow.
    in_public_type: bool,
}

impl<'a, 'cx> Visibility<'a, 'cx> {
    pub fn new(source: &'a Source<'a, 'cx>, krate: &Crate) -> Self {
        let mut public_types = PublicTypes::default();
        for item in &krate.items {
            public_types.visit_item(item);
        }
        Self {
            source,
            public_types: public_types.names,
            in_public_type: false,
        }
    }

    fn holds_public_members(&self, item: &Item) -> bool {
        match &item.kind {
            ItemKind::Impl(implementation) => {
                implementation.of_trait.is_none()
                    && matches!(&implementation.self_ty.kind, TyKind::Path(_, path)
                    if path.segments.last().is_some_and(|segment| {
                        self.public_types.contains(&segment.ident.name)
                    }))
            }
            // A re-export is the export boundary itself: `pub(crate) use` shares an item with the
            // crate without making it public.
            ItemKind::Use(_) => true,
            _ => is_type(item) && matches!(item.vis.kind, VisibilityKind::Public),
        }
    }
}

impl<'ast> Visitor<'ast> for Visibility<'_, '_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if item.span.from_expansion() || is_cfg_test(&item.attrs) {
            return;
        }
        let outer = self.in_public_type;
        self.in_public_type = self.holds_public_members(item);
        walk_item(self, item);
        self.in_public_type = outer;
    }

    fn visit_vis(&mut self, vis: &'ast AstVisibility) {
        if let VisibilityKind::Restricted { path, .. } = &vis.kind
            && !self.in_public_type
            && !vis.span.from_expansion()
            && path
                .segments
                .last()
                .is_some_and(|segment| segment.ident.name.as_str() != "self")
        {
            self.source.lint(
                LAYOUT_RESTRICTED_VISIBILITY,
                vis.span,
                "use plain `pub` and control exposure through `mod.rs`/`lib.rs` exports, or keep the item private; restricted visibility is only for re-exports and for fields and inherent methods of `pub` types"
                    .to_owned(),
            );
        }
    }
}
