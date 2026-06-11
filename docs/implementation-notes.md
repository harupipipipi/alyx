# Implementation Notes

Date: 2026-06-11

## Current Repository State

- The workspace contains baseline crates for IR, plan, compiler, executor, widgets, runtime, web, host, native adapters, CLI, and a thin `alyx-core` facade.
- `alyx-core` intentionally depends only on the nested `alyx-ir`, `alyx-plan`, and `alyx-executor` crates.
- Platform-facing crates depend outward from core:
  - `alyx-widgets`
  - `alyx-runtime`
  - `alyx-web`
  - `alyx-host`
  - `alyx-native`
  - `alyx-cli`
- Runtime-backed web export uses `EventPlan` hit-area IDs when annotating DOM nodes for browser events.
- Host tests include an HTTP `__alyx_event` regression that uses generated DOM event IDs from child text and verifies runtime state dispatch.
- Static preview serving rejects parent/root/prefix path components before reading files from `output_dir`.

## What This PR Should Claim

- Baseline crate layout and APIs exist.
- The compiler/runtime/event bridge is test-covered enough for a first scaffold.
- Local host/static export contract files are produced.
- Native and web surfaces are adapter/demo-level, not production-complete renderers.

## What This PR Should Not Claim

- Full browser automation coverage.
- A production native renderer.
- A real wasm application artifact.
- GitHub-hosted CI success before check runs exist for the pushed branch.

## Local Verification Run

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
- Native example builds; `native_pixels` and `native_wgpu` required `CARGO_PROFILE_DEV_DEBUG=0` in this low-disk local checkout.

## Follow-Up Work

- Add Playwright or browser-driven tests for actual DOM click/focus/key dispatch.
- Replace placeholder `app.wasm` with a real wasm build pipeline.
- Promote native examples into real renderer implementations when backend requirements are clear.
