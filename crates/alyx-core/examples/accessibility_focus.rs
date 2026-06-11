use alyx_core::ir::{
    AccessibilityMetadata, Align, Color, FlexDirection, FlexLayout, Font, HitArea, IrNode, Justify,
    Layout, Padding, Role, Size, Text, TextStyle,
};

#[derive(Clone, Debug)]
enum Msg {
    Focus,
    Blur,
    Submit,
}

fn main() {
    let target = HitArea::new(
        Layout::Flex(FlexLayout {
            direction: FlexDirection::Row,
            gap: 8.0,
            padding: Padding {
                left: 8.0,
                top: 6.0,
                right: 8.0,
                bottom: 6.0,
            },
            align: Align::Center,
            justify: Justify::Start,
        }),
        IrNode::Text(Text {
            content: "accessibility focus target".to_string(),
            style: TextStyle {
                font: Font {
                    family: "system-ui".to_string(),
                },
                size: 14.0,
                color: Color {
                    r: 0.2,
                    g: 0.2,
                    b: 0.2,
                    a: 1.0,
                },
            },
            size: Size {
                width: 220.0,
                height: 24.0,
            },
        }),
        None,
        None,
    )
    .focus(Msg::Focus)
    .blur(Msg::Blur)
    .submit(Msg::Submit)
    .accessibility(
        AccessibilityMetadata::new()
            .role(Role::Button)
            .label("Focus target")
            .focusable(true),
    );

    let node = IrNode::HitArea(target);
    println!("hit area size: {:?}", node.size());
}
