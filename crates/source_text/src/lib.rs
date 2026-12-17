//! Reading Rust source text where the expanded syntax tree no longer shows what was written.
//!
//! An attribute macro such as `#[tokio::main]` rewrites the body of the function it is put on, so
//! after expansion a one-line `main` has several statements. The source text still has one.

mod statements;

pub use statements::body_statement_count;
