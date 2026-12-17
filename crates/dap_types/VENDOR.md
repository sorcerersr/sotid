# Vendored crate

Vendored from the `dap-types` subcrate of https://github.com/zed-industries/dap-types
at commit `1b461b310481d01e02b2603c16d7144b926339f8` on 2026-12-16, to remove
a GitHub git dependency from the workspace.

Contents copied: the `dap-types/` subdirectory (`Cargo.toml`, licenses,
readme, `src/`). The repository's `generator/` subcrate (which regenerates
`src/` from `schema.json`) was not vendored; if the DAP schema needs
regenerating, run the generator from the upstream repository.

To update: re-copy the `dap-types/` subdirectory at the desired commit and
re-verify the types used by `crates/dap`.