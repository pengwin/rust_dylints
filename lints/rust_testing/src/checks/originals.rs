use rustc_ast::visit::{Visitor, walk_item};
use rustc_ast::{Block, Item, ItemKind};
use rustc_span::Symbol;

/// Finds the function a test macro nested in the entry function it generated.
///
/// rstest keeps the function the user wrote, under its own name, inside the generated entry
/// function; a runtime macro applied afterwards (`#[tokio::test]`) moves it deeper, into the
/// block it runs.
pub struct Originals<'ast> {
    name: Symbol,
    bodies: Vec<&'ast Block>,
}

impl<'ast> Originals<'ast> {
    /// The bodies of the functions called `name` anywhere in an entry function body.
    pub fn bodies_in(name: Symbol, entry_body: &'ast Block) -> Vec<&'ast Block> {
        let mut originals = Self {
            name,
            bodies: Vec::new(),
        };
        originals.visit_block(entry_body);
        originals.bodies
    }
}

impl<'ast> Visitor<'ast> for Originals<'ast> {
    fn visit_item(&mut self, item: &'ast Item) {
        if let ItemKind::Fn(function) = &item.kind
            && item
                .kind
                .ident()
                .is_some_and(|ident| ident.name == self.name)
        {
            self.bodies.extend(function.body.as_deref());
            return;
        }
        walk_item(self, item);
    }
}
