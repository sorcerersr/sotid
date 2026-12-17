# Vendored crate

Vendored from https://github.com/zed-industries/tree-sitter-git-commit
(a fork of tree-sitter/tree-sitter-gitcommit) at commit
`88309716a69dd13ab83443721ba6e0b491d37ee9` on 2026-12-16, to remove a GitHub
git dependency from the workspace.

Contents copied: `Cargo.toml`, `LICENSE`, `grammar.js`, `src/`, `queries/`,
and `bindings/` (the `node` and `rust` bindings; the Rust binding's `build.rs`
and `lib.rs` are referenced by the crate's `[lib] path` and `build` keys).
Tests were dropped.

To update: re-copy from the upstream repository at the desired commit and
re-verify the `tree_sitter_gitcommit::LANGUAGE` entry point used by
`crates/grammars` and `crates/languages`.