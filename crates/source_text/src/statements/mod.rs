//! Counting the statements a function body has in its source text.

mod count;
#[cfg(test)]
mod count_tests;
mod scanner;

pub use count::body_statement_count;
