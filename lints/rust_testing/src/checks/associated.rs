use rustc_ast::visit::{Visitor, walk_ty};
use rustc_ast::{AssocItem, AssocItemKind, FnRetTy, Impl, PathSegment, Ty, TyKind};
use rustc_span::Symbol;
use rustc_span::symbol::kw;

/// Looks for the type an `impl` block is for in a return type.
struct MentionsOwnType {
    own: Option<Symbol>,
    found: bool,
}

impl<'ast> Visitor<'ast> for MentionsOwnType {
    fn visit_path_segment(&mut self, segment: &'ast PathSegment) {
        let name = segment.ident.name;
        self.found |= name == kw::SelfUpper || self.own == Some(name);
        rustc_ast::visit::walk_path_segment(self, segment);
    }

    fn visit_ty(&mut self, ty: &'ast Ty) {
        self.found |= matches!(ty.kind, TyKind::ImplicitSelf);
        walk_ty(self, ty);
    }
}

/// The associated functions of an inherent `impl` which are helper functions in disguise:
/// written by hand, without a `self` receiver and not returning their own type (a constructor,
/// or a factory such as `fn strategy() -> impl Strategy<Value = Self>`, stays).
pub fn helper_functions(implementation: &Impl) -> impl Iterator<Item = &AssocItem> {
    let own = match &implementation.self_ty.kind {
        TyKind::Path(_, path) => path.segments.last().map(|segment| segment.ident.name),
        _ => None,
    };
    implementation
        .items
        .iter()
        .map(|item| &**item)
        .filter(move |item| {
            let AssocItemKind::Fn(function) = &item.kind else {
                return false;
            };
            let declaration = &function.sig.decl;
            let builds_own_type = match &declaration.output {
                FnRetTy::Ty(ty) => {
                    let mut mentions = MentionsOwnType { own, found: false };
                    mentions.visit_ty(ty);
                    mentions.found
                }
                FnRetTy::Default(_) => false,
            };
            !item.span.from_expansion() && !declaration.has_self() && !builds_own_type
        })
}
