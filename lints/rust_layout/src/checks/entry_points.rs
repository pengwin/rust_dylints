use lint_support::{Module, Source};
use rustc_ast::visit::{Visitor, walk_block};
use rustc_ast::{Block, Fn, Item};

/// Attributes of the functions a proc macro crate must declare in its root.
const PROC_MACRO_ATTRIBUTES: [&str; 3] =
    ["proc_macro", "proc_macro_derive", "proc_macro_attribute"];

/// The functions which may stay in a root file because the language puts them there.
pub struct EntryPoints<'a, 'cx> {
    source: &'a Source<'a, 'cx>,
}

impl<'a, 'cx> EntryPoints<'a, 'cx> {
    pub const fn new(source: &'a Source<'a, 'cx>) -> Self {
        Self { source }
    }

    /// A `main` which only delegates, or a proc macro entry point in the crate root.
    pub fn allows(&self, module: &Module<'_>, item: &Item, function: &Fn) -> bool {
        (module.is_root && is_proc_macro(item)) || self.is_delegating_main(item, function)
    }

    /// `main` with at most one statement. An attribute macro such as `#[tokio::main]` rewrites
    /// the body into several statements, so when the expanded body is longer what the user wrote
    /// decides: the source text of the function, or the blocks the macro kept from it.
    fn is_delegating_main(&self, item: &Item, function: &Fn) -> bool {
        let Some(body) = function.body.as_ref().filter(|_| is_main(item)) else {
            return is_main(item);
        };
        if body.stmts.len() <= 1 {
            return true;
        }
        if item.span.from_expansion() {
            // Nothing written by hand inside: the whole function is generated.
            WrittenBlocks::statements_in(body).is_none_or(|written| written <= 1)
        } else {
            self.source
                .snippet(item.span)
                .and_then(|text| source_text::body_statement_count(&text))
                .is_some_and(|written| written <= 1)
        }
    }
}

/// Counts the statements of the outermost blocks which were written by hand inside a generated
/// function body.
#[derive(Default)]
struct WrittenBlocks {
    statements: Option<usize>,
}

impl WrittenBlocks {
    fn statements_in(body: &Block) -> Option<usize> {
        let mut written = Self::default();
        written.visit_block(body);
        written.statements
    }
}

impl<'ast> Visitor<'ast> for WrittenBlocks {
    fn visit_block(&mut self, block: &'ast Block) {
        if block.span.from_expansion() {
            walk_block(self, block);
        } else {
            self.statements = Some(self.statements.unwrap_or(0) + block.stmts.len());
        }
    }
}

/// Whether an item is a function called `main`.
pub fn is_main(item: &Item) -> bool {
    matches!(item.kind, rustc_ast::ItemKind::Fn(_))
        && item
            .kind
            .ident()
            .is_some_and(|ident| ident.name.as_str() == "main")
}

fn is_proc_macro(item: &Item) -> bool {
    item.attrs.iter().any(|attr| {
        attr.name()
            .is_some_and(|name| PROC_MACRO_ATTRIBUTES.contains(&name.as_str()))
    })
}
