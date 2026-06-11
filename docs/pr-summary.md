# PR Summary (PR #4 remediation baseline)

## Summary

This branch keeps PR #4 as a baseline/scaffold implementation rather than a completed platform. It resolves the merge conflicts, restores a thin `alyx-core`, and fixes the event/security/CI issues found in review.

## Key Fixes

- `alyx-core` now only re-exports `ir`, `plan`, and `executor`.
- Duplicate root `alyx-ir`, `alyx-plan`, and `alyx-executor` crates were removed in favor of the nested layout from `main`.
- Runtime-backed web export now annotates DOM with hit-area event IDs, so child text/image clicks can resolve to the correct handler.
- `alyx-host` no longer falls back to coordinate keyup dispatch when explicit IDs are present but unresolved.
- Static preview serving rejects path traversal before joining request paths to `output_dir`.
- CI native example checks use `cargo build` instead of invalid `cargo check --no-run`.
- Full-stack integration tests moved out of `alyx-core` to keep core dependencies thin.
- Added a runtime-backed HTTP event regression that reads generated DOM event IDs and posts them to `__alyx_event`, covering the browser click path that previously lost handlers.

## Current Scope

- IR, plan, compiler, executor, widgets, runtime, web, host, native adapter, and CLI crates are present.
- Web and native layers are scaffold/baseline surfaces.
- Static bundle generation writes the expected contract files, but `app.wasm` remains a placeholder until a real wasm app build pipeline exists.

## Verification

Local verification run in this branch:

- `cargo test --workspace`
- `cargo test --workspace --all-features`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo fmt --all`
- `cargo fmt --all -- --check`
- `cargo build --workspace --all-features`
- `cargo doc --workspace --no-deps --all-features`
- `cargo build --workspace --target wasm32-unknown-unknown`
- CLI help/build-web/serve HTTP smoke
- Host runtime HTTP event dispatch test for child text clicks using generated DOM event IDs
- Native example builds; `native_pixels` and `native_wgpu` used `CARGO_PROFILE_DEV_DEBUG=0` locally because the checkout disk was nearly full.

Hosted GitHub CI evidence still needs to come from a pushed branch/check run.

## Follow-Up

- Add real browser automation for click/focus/key behavior beyond the current HTTP event-path regression.
- Replace placeholder `app.wasm` with an actual wasm build artifact.
- Expand native renderers beyond adapter/demo coverage.
