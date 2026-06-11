# Completion Checklist (PR #4)

## Completed In This Remediation

- [x] Workspace conflicts resolved against current `main`.
- [x] `alyx-core` kept thin (`ir`, `plan`, `executor` only).
- [x] Widget/compiler/runtime baseline compiles and is covered by tests.
- [x] Web DOM event IDs align with `EventPlan` hit-area IDs.
- [x] Runtime-backed HTTP event dispatch uses generated DOM event IDs for child text clicks.
- [x] Host keyup explicit-ID dispatch no longer falls back by coordinates.
- [x] Static server path traversal is rejected.
- [x] CI native example commands avoid `cargo check --no-run`.
- [x] Integration test moved to root `tests/phase_integration.rs`.
- [x] Local baseline and CI-like verification passed where disk allowed.

## Baseline Only

- [ ] Browser automation matrix for real DOM interactions.
- [ ] Production native renderer implementation.
- [ ] Real wasm application bundle output.
- [ ] GitHub-hosted CI/check-run evidence after pushing this branch.

## Local Evidence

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
- Native examples built locally; `native_pixels` and `native_wgpu` were run with `CARGO_PROFILE_DEV_DEBUG=0` due local disk pressure.
