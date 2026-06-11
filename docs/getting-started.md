# Getting Started

## 1) Install dependencies

```bash
cargo build
```

## 2) Build a widget tree

Use widgets and convert to IR with `IntoIr`.

```rust
use alyx_core::ir::*;
use alyx_widgets::*;

let root = Widget::Container(ContainerWidget {
    children: vec![
        Widget::Text(TextWidget::new("Alyx").size(120.0, 24.0)),
        Widget::Button(ButtonWidget {
            label: TextWidget::new("Save"),
            on_click: None,
        }),
    ],
    layout: Layout::Flex(FlexLayout {
        direction: FlexDirection::Column,
        gap: 8.0,
        padding: Padding {
            left: 8.0,
            top: 8.0,
            right: 8.0,
            bottom: 8.0,
        },
        align: Align::Start,
        justify: Justify::Start,
    }),
}).into_ir();
```

## 3) Compile and render

```rust
let output = alyx_compiler::compile(&root, Size { width: 320.0, height: 120.0 });
println!("nodes: {}", output.rp.nodes.len());
```

## 4) Drive state

Implement `App`, then connect `HeadlessRuntime` + a renderer.

```rust
use alyx_core::{executor::MemoryRenderer, ir::Size};
use alyx_runtime::{App, HeadlessRuntime};

let mut runtime = HeadlessRuntime::new(MyApp, Size { width: 320.0, height: 120.0 });
let mut renderer = MemoryRenderer::default();
runtime.step(&mut renderer);
```

## 5) Ergonomic widget API entry points

`alyx-widgets` provides compact helpers:

- `text("label")`
- `button("label") -> ButtonBuilder`
- `row([..])` and `column([..])`

`alyx-core` is intentionally thin and does not re-export widgets or runtime.
