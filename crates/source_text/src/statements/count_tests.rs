use rstest::rstest;

use super::count::body_statement_count;

#[rstest]
#[case::empty("fn main() {}", Some(0))]
#[case::one_expression("fn main() { app::run() }", Some(1))]
#[case::one_statement("fn main() { app::run(); }", Some(1))]
#[case::async_delegation(
    "async fn main() -> Result<(), Box<dyn std::error::Error>> {\n    app::run().await\n}",
    Some(1)
)]
#[case::two_statements("fn main() { let app = App::new(); app.run() }", Some(2))]
#[case::statement_and_expression("fn main() { setup(); run() }", Some(2))]
#[case::nested_blocks_count_once("fn main() { run(|| { a(); b(); }) }", Some(1))]
#[case::block_statement_then_call("fn main() { if x { a(); } run(); }", Some(2))]
#[case::struct_literal_statement("fn main() { let a = A { b: 1 }; }", Some(1))]
#[case::block_with_method_chain("fn main() { async { run() }.await }", Some(1))]
#[case::match_expression("fn main() { match run() { Ok(()) => {} Err(_) => {} } }", Some(1))]
#[case::if_else_counts_twice("fn main() { if a { b() } else { c() } }", Some(2))]
#[case::semicolon_in_string("fn main() { run(\"a;b}\") }", Some(1))]
#[case::semicolon_in_comments("fn main() { // a; b;\n /* c; */ run() }", Some(1))]
#[case::char_literals("fn main() { run(';', '}', '\\n') }", Some(1))]
#[case::lifetime_is_not_a_literal("fn main<'a>(x: &'a str) { run(x); stop() }", Some(2))]
#[case::array_type_in_signature("fn main(x: [u8; 2]) { run(x) }", Some(1))]
#[case::declaration_only("fn main();", None)]
fn counts_outermost_statements(#[case] function: &str, #[case] expected: Option<usize>) {
    assert_eq!(body_statement_count(function), expected);
}
