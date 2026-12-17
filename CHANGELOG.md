# Changelog

## 0.0.2

Found while adapting a real workspace (v-actor) to the lints.

- All libraries: a lint is reported from the node it belongs to instead of from the crate, so
  `#[allow(..)]` (or `#[cfg_attr(dylint_lib = "..", allow(..))]`) on one item, on a `mod`
  declaration or at the top of a file now works. Before, only a crate-wide allow had any effect.
- `layout_root_file_logic`: proc macro entry points (`#[proc_macro]`, `#[proc_macro_derive]`,
  `#[proc_macro_attribute]`) may stay in the crate root. A `main` written as one statement is
  accepted under an attribute macro which rewrites its body (`#[tokio::main]`), and a longer one
  is no longer skipped when the macro gives it an expansion span. A file directly in an integration
  test directory (new option `test_dirs`, default `["tests"]`) is a test file, whatever its name;
  before, only `*_tests.rs` and `*_test.rs` roots escaped the lint.
- `layout_oversized_file`: test files are checked too (`*_tests.rs`, `#[cfg(test)]` modules in
  their own file, integration tests). Before, a test file had no size limit.
- `layout_restricted_visibility`: `pub(crate)`, `pub(super)` and `pub(in ..)` are accepted on the
  fields and inherent methods of a `pub` struct, enum or union, where re-exports cannot narrow
  exposure, and on re-exports themselves (`pub(crate) use`), which share an item inside the crate
  without making it public. Other items are rejected as before.
- `testing_plain_test`: a test from any macro other than `test_macros` (new option, default
  `["rstest"]`) is a plain test, so `#[tokio::test]` or `#[test_log::test]` without `#[rstest]`
  above it is reported. Before, every macro-generated test passed as an rstest test.
- `testing_inline_arrange`: follows the test body through a runtime test macro
  (`#[rstest]` + `#[tokio::test]`). An empty collection built without arguments (`Vec::new()`,
  `vec![]`; new option `collector_types`) is no longer reported: the test fills it with results.
- `testing_helper_fn`: reports associated functions of an inherent `impl` in test code which take
  no `self` and do not return their own type.
- Fixtures: `fixtures/expected/*.txt` now give the number of places per lint, not only the lint
  names; new `fixtures/macros` proc macro crate; the `good` fixture compiles again, so its binary
  and integration test are linted.
- New helper crate `source_text` (statement count of a function body from its source text).

## 0.0.1

First public release: three Dylint libraries over one pinned nightly.

- `rust_layout` (any Rust project): `layout_restricted_visibility`, `layout_root_file_logic`,
  `layout_forbidden_file`, `layout_oversized_file`, `layout_crate_dependency`,
  `layout_missing_module_doc`, `layout_flat_crate_root`. Options include `max_file_lines` (default
  500), `max_file_lines_by_dir`, `contract_crates` and `composition_crates`.
- `rust_testing` (rstest): `testing_plain_test`, `testing_helper_fn`, `testing_inline_arrange`.
- `bevy_layout` (Bevy feature crates): `bevy_flat_layer`, `bevy_data_too_wide`,
  `bevy_plugin_too_large`, `bevy_mixed_feature`, `bevy_unlayered_module`,
  `bevy_registration_outside_plugin`, `bevy_layer_dependency`, `bevy_system_in_data`,
  `bevy_misplaced_type`, `bevy_exclusive_system`, `bevy_system_write_access`,
  `bevy_misplaced_scene`.
- `ignored_paths` (all libraries): glob patterns (`globset`) for the files no lint inspects, by default
  `**/target/**`, `**/generated/**` and `**/*generated.rs`.
- Toolchain: `nightly-2026-08-20` (see `rust-toolchain.toml`).
- License: MIT.
