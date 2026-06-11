# Alyx

![Status](https://img.shields.io/badge/status-in%20progress-yellow)

Alyx is a Rust-first, cross-platform UI concept composed of:

- `alyx-ir`: renderer-independent UI intermediate representation
- `alyx-plan`: rendering and event plan models
- `alyx-compiler`: IR -> plan compiler
- `alyx-runtime`: state + view + update loop
- `alyx-executor`: generic rendering and event plan executors
- `alyx-web`: web export and browser event helpers
- `alyx-host`: local preview / static dist helpers
- `alyx-native`: native adapter abstraction layer
- `alyx-core`: thin facade for IR, plan, and executor types
- `alyx-cli`: package for host build/serve smoke flow (binary: `alyx`)

## What is included in this repository

This repository now contains a baseline implementation pass that adds:

1. Extended IR model (node IDs, element IDs, accessibility metadata)
2. Widget-level API and conversion into IR
3. Compiler output of `RenderingPlan`, `EventPlan`, and `HandlerTable`
4. Basic runtime loop with `HeadlessRuntime`
5. Executor traits and test-oriented renderers
6. Web/static export and hosting helpers
7. Native adapter traits and skeleton extension points
8. Documentation set for architecture and workflows
9. Expanded examples (hello/counter/layout/web_counter/form/image/static_export/nested_layout/accessibility_focus)

## Static web bundle contract

`alyx-host` build artifacts use a fixed file contract for deployment:

- `index.html`
- `manifest.json`
- `alyx-manifest.json`
- `app.wasm`
- `alyx-loader.js`

## Quick start

```rust
use alyx_core::{executor::MemoryRenderer, ir::*};
use alyx_runtime::{App, Command, HeadlessRuntime};
use alyx_widgets::*;

#[derive(Clone)]
enum Msg {
    Increment,
}

struct DemoApp;

impl App for DemoApp {
    type Message = Msg;
    type State = u32;

    fn initial_state(&self) -> Self::State {
        0
    }

    fn update(&self, state: &mut Self::State, message: Self::Message) -> Vec<Command<Self::Message>> {
        match message {
            Msg::Increment => {
                *state += 1;
                vec![Command::None]
            }
        }
    }

    fn view(&self, state: &Self::State) -> alyx_core::ir::IrNode<Self::Message> {
        Widget::Container(ContainerWidget {
            children: vec![
                Widget::Text(TextWidget::new(format!("count: {state}")).size(120.0, 24.0)),
                Widget::Button(ButtonWidget {
                    label: TextWidget::new("increment").size(80.0, 24.0),
                    on_click: Some(Msg::Increment),
                }),
            ],
            layout: Layout::Flex(FlexLayout {
                direction: FlexDirection::Column,
                gap: 8.0,
                padding: Padding {
                    left: 12.0,
                    top: 12.0,
                    right: 12.0,
                    bottom: 12.0,
                },
                align: Align::Start,
                justify: Justify::Start,
            }),
        })
        .into_ir()
    }
}

fn main() {
    let mut runtime = HeadlessRuntime::new(DemoApp, Size { width: 320.0, height: 120.0 });
    let mut renderer = MemoryRenderer::default();
    runtime.step(&mut renderer);
}
```

## Event handling support

- `EventPlan` carries typed hit areas (`Click`, `Hover`, `PointerDown`, `PointerUp`, `PointerMove`, `KeyDown`, `KeyUp`, `Focus`, `Blur`, `Submit`, `NavigateBack`, `NavigateForward`).
- `HeadlessRuntime` includes helper dispatch methods for core input/events and carries navigation events through runtime event payloads.
- `HitArea` supports builder methods for pointer/keyboard/focus/submit handlers.

## Workspace crates

- `alyx-core`
- `alyx-ir`
- `alyx-plan`
- `alyx-compiler`
- `alyx-widgets`
- `alyx-runtime`
- `alyx-executor`
- `alyx-web`
- `alyx-host`
- `alyx-native`
- `alyx-cli`

## Notes

This implementation is a baseline/scaffold pass. The core pipeline, host bridge, and adapter boundaries are present, but browser automation, native renderer completeness, and real wasm app output remain follow-up work.

## Verification commands

Useful local verification commands:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo build --workspace`
- `cargo doc --workspace --no-deps --all-features`
- `rustup target add wasm32-unknown-unknown`
- `cargo build --target wasm32-unknown-unknown --workspace`
- `cargo run --package alyx-cli -- --help`
- `cargo run --package alyx-cli --bin alyx -- --help`
- `cargo run --package alyx-cli -- build-web dist`
- `cargo build --package alyx-native --example native --features winit-backend`
- `cargo build --package alyx-native --example native_pixels --features pixels-backend`
- `cargo build --package alyx-native --example native_wgpu --features wgpu-backend`

### Verification status

- Local baseline verification has been run for workspace tests, all-features tests, clippy, fmt check, workspace build, docs, wasm build, CLI smoke, and native example builds.
- `native_pixels` and `native_wgpu` were built locally with `CARGO_PROFILE_DEV_DEBUG=0` because this checkout was near its disk limit.
- Hosted CI/check-run evidence depends on the branch being pushed and GitHub Actions running.

## Current deferred items

- Browser deployment hardening (non-local preview deployment workflows) remains a follow-up.
- Expanded browser-side interactive smoke coverage beyond generated-ID HTTP event checks remains a follow-up.
- `app.wasm` is currently a placeholder contract file, not a real application wasm artifact.
- Native renderers are adapter/demo coverage, not production-complete renderer implementations.
- Additional hosted CI matrix reporting consistency is a follow-up.

### Native demo

- Run the native event loop example with `winit` enabled:
  - `cargo run --package alyx-native --example native --features winit-backend`
- Run the native pixel renderer example:
  - `cargo run --package alyx-native --example native_pixels --features pixels-backend`
- Run the native wgpu renderer example:
  - `cargo run --package alyx-native --example native_wgpu --features wgpu-backend`

`Alyx` is now in a PR #4 baseline state, with incomplete platform work tracked explicitly.

Rust workspace for Alyx core crates.

The workspace now lives at the repository root, and the Rust crates are grouped under `crates/`:

- `crates/alyx-core`
  - `crates/alyx-core/alyx-ir`
  - `crates/alyx-core/alyx-plan`
  - `crates/alyx-core/alyx-executor`
- `crates/alyx-compiler`
- `crates/alyx-widgets`
- `crates/alyx-runtime`
- `crates/alyx-web`
- `crates/alyx-host`
- `crates/alyx-native`
- `crates/alyx-cli`

For project details, see [docs/alyx-overview.md](docs/alyx-overview.md).

## License

MIT OR Apache-2.0
