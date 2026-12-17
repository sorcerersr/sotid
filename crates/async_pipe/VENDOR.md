# Vendored crate

Vendored from https://github.com/zed-industries/async-pipe-rs (a fork of
routerify/async-pipe-rs) at commit `82d00a04211cf4e1236029aa03e6b6ce2a74c553`
on 2026-12-16, to remove a GitHub git dependency from the workspace.

Contents copied: `Cargo.toml`, `LICENSE`, `README.md`, `src/`. Examples and
IDE files were dropped.

To update: re-copy from the upstream repository at the desired commit and
re-verify the `async_pipe::PipeReader`/`PipeWriter` API used by `crates/dap`
and `crates/lsp`.