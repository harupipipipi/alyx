use alyx_core::ir::{
    Align, Color, Container, FlexDirection, FlexLayout, Font, IrNode, Justify, Layout, Padding,
    Size, Text, TextStyle,
};

fn main() {
    let root: IrNode<()> = IrNode::Container(Container::new(
        vec![
            text("sidebar", 64.0, 20.0),
            IrNode::Container(Container::new(
                vec![text("count", 60.0, 24.0), text("value: 0", 90.0, 24.0)],
                Layout::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    gap: 8.0,
                    padding: Padding::default(),
                    align: Align::Start,
                    justify: Justify::Start,
                }),
            )),
        ],
        Layout::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: 8.0,
            padding: Padding {
                left: 10.0,
                top: 10.0,
                right: 10.0,
                bottom: 10.0,
            },
            align: Align::Start,
            justify: Justify::Start,
        }),
    ));

    println!("nested layout size: {:?}", root.size());
}

fn text(content: &str, width: f32, height: f32) -> IrNode<()> {
    IrNode::Text(Text {
        content: content.to_string(),
        style: TextStyle {
            font: Font {
                family: "system-ui".to_string(),
            },
            size: 14.0,
            color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        size: Size { width, height },
    })
}
