//! Attribute macros standing in for the entry point and test macros of an async runtime.
//!
//! Like `#[tokio::main]` and `#[tokio::test]` they move the body of the function into a
//! value and run it, so the expanded function has more statements than the source. A proc macro
//! crate must declare its macros in the crate root: the lints leave them alone.

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// Stand-in for `#[tokio::main]`.
#[proc_macro_attribute]
pub fn entry(_arguments: TokenStream, function: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = function.into_iter().collect();
    let Some(TokenTree::Group(body)) = tokens.pop() else {
        return "compile_error!(\"expected a function with a body\");".parse().unwrap_or_default();
    };
    let run: TokenStream = "let body = || BODY; body()".parse().unwrap_or_default();
    let wrapped = run
        .into_iter()
        .map(|token| match token {
            TokenTree::Ident(ident) if ident.to_string() == "BODY" => TokenTree::Group(body.clone()),
            other => other,
        })
        .collect();
    tokens.push(TokenTree::Group(Group::new(Delimiter::Brace, wrapped)));
    tokens.into_iter().collect()
}

/// Stand-in for `#[tokio::test]`: the same rewrite, plus the `#[test]` attribute.
#[proc_macro_attribute]
pub fn wrapped_test(arguments: TokenStream, function: TokenStream) -> TokenStream {
    let test: TokenStream = "#[test]".parse().unwrap_or_default();
    test.into_iter().chain(entry(arguments, function)).collect()
}
