use alyx_core::ir::*;
use alyx_widgets::*;

fn main() {
    let root: alyx_core::ir::IrNode<()> = Widget::Container(ContainerWidget::column(vec![
        Widget::Text(TextWidget::new("Hello Alyx").size(200.0, 24.0)),
        Widget::Text(TextWidget::new("Complete UI pipeline demo").size(240.0, 18.0)),
    ]))
    .into_ir();

    let output = alyx_compiler::compile(
        &root,
        Size {
            width: 320.0,
            height: 120.0,
        },
    );
    println!("rendered nodes: {}", output.rp.nodes.len());
}
