# Vendored crate

Vendored from https://github.com/camdencheek/tree-sitter-go-mod at commit
`2e886870578eeba1927a2dc4bd2e2b3f598c5f9a` on 2026-12-16, to remove a GitHub
git dependency from the workspace.

Contents copied: `Cargo.toml`, `LICENSE`, `grammar.js`, `src/`, `queries/`,
and `bindings/` (all language bindings — `c`, `go`, `node`, `python`, `rust`,
`swift`; the Rust binding's `build.rs` and `lib.rs` are referenced by the
crate's `[lib] path` and `build` keys). Tests were dropped.

The package name is `tree-sitter-gomod` (upstream naming); the workspace
dependency is named `tree-sitter-go-mod` with a `package = "tree-sitter-gomod"`
rename.

To update: re-copy from the upstream repository at the desired commit and
re-verify the `tree_sitter_go_mod::LANGUAGE` entry point used by
`crates/grammars`.