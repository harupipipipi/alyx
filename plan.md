# Alyx PR #4 Remediation Plan

## Rules

- Mark `[x]` only when code and verification have actually landed in this branch.
- Keep scaffold/baseline work separate from production-complete claims.
- Keep `alyx-core` thin: IR, plan, and executor facade only.

## Completed

- [x] Resolve PR #4 merge conflicts against current `main`.
  - Kept the nested `crates/alyx-core/alyx-ir`, `alyx-plan`, and `alyx-executor` layout from `main`.
  - Removed duplicate root `alyx-ir` / `alyx-plan` / `alyx-executor` workspace members.
- [x] Remove heavyweight unconditional dependencies from `alyx-core`.
  - `alyx-core` now depends only on its local `alyx-ir`, `alyx-plan`, and `alyx-executor` crates.
  - `alyx-host`, `alyx-web`, `alyx-native`, `alyx-runtime`, `alyx-widgets`, and `alyx-compiler` depend outward from core instead.
- [x] Align browser DOM event IDs with `EventPlan` hit-area IDs.
  - Runtime-backed HTML export now receives both `RenderingPlan` and `EventPlan`.
  - Rendered DOM nodes keep their render IDs and also get `data-event-node-id` / `data-event-element-id` when covered by a hit area.
  - The browser event bridge prefers event IDs when dispatching.
- [x] Remove the `KeyUp` explicit-ID fallback contradiction in `alyx-host`.
  - If a keyup event supplies explicit IDs, unresolved IDs no longer fall back to coordinate dispatch.
  - ID-less keyup events still use coordinate dispatch.
- [x] Block path traversal in the static preview server.
  - Request paths are normalized component-by-component.
  - Parent/root/prefix components are rejected before joining with `output_dir`.
- [x] Fix CI commands that used `cargo check --no-run`.
  - Native example checks now use `cargo build --package alyx-native --example ... --features ...`.
- [x] Move full-stack integration coverage out of `alyx-core`.
  - The integration test now lives at `tests/phase_integration.rs`.
  - `alyx-core/examples` are core-only IR examples.
- [x] Add targeted regression tests.
  - Web DOM hit-area ID emission.
  - Runtime-backed HTTP `__alyx_event` click dispatch using generated DOM event IDs.
  - Runtime unknown-ID keyboard dispatch behavior.
  - Host path traversal rejection.
- [x] Run local baseline verification.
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
  - Native example builds:
    - `native` with `winit-backend`
    - `native_pixels` with `pixels-backend` using `CARGO_PROFILE_DEV_DEBUG=0` locally due disk pressure
    - `native_wgpu` with `wgpu-backend` using `CARGO_PROFILE_DEV_DEBUG=0` locally due disk pressure

## Still Baseline / Not Complete

- [ ] Full browser automation coverage.
  - Current coverage includes generated DOM IDs plus HTTP event dispatch through `serve_one_runtime`, but does not yet run a real browser click/focus matrix.
- [ ] Native renderer completeness.
  - Native crates expose adapters and examples; they are not production renderer implementations.
- [ ] Real wasm application artifact.
  - `app.wasm` in the static bundle is still a placeholder contract file, not an application wasm build output.
- [ ] Hosted CI evidence on GitHub.
  - Local cargo verification exists in this branch; GitHub check-run/status evidence still depends on the PR branch being pushed and CI running.
