use alyx_core::executor::MemoryRenderer;
use alyx_core::ir::{
    Align, FlexDirection, FlexLayout, ImageSource, Justify, Layout, Padding, Size,
};
use alyx_runtime::{App, HeadlessRuntime};
use alyx_widgets::*;

#[derive(Clone)]
enum Msg {
    Reset,
}

fn main() {
    let mut runtime = HeadlessRuntime::new(
        ImageDemo,
        Size {
            width: 320.0,
            height: 120.0,
        },
    );
    let mut renderer = MemoryRenderer::default();
    runtime.step(&mut renderer);
}

struct ImageDemo;

impl App for ImageDemo {
    type Message = Msg;
    type State = ();

    fn initial_state(&self) -> Self::State {}

    fn update(
        &self,
        _state: &mut Self::State,
        message: Self::Message,
    ) -> Vec<alyx_runtime::Command<Self::Message>> {
        match message {
            Msg::Reset => vec![alyx_runtime::Command::None],
        }
    }

    fn view(&self, _state: &Self::State) -> alyx_core::ir::IrNode<Self::Message> {
        Widget::Container(ContainerWidget {
            children: vec![
                Widget::Text(TextWidget::new("logo preview").size(120.0, 24.0)),
                Widget::Image(
                    ImageWidget::new(ImageSource::Url("https://example.com/logo.png".to_string()))
                        .size(128.0, 64.0),
                ),
                Widget::Link(LinkWidget::new("open website", "https://example.com", None)),
                Widget::Button(ButtonWidget::text("reset", Msg::Reset)),
            ],
            layout: Layout::Flex(FlexLayout {
                direction: FlexDirection::Column,
                gap: 6.0,
                padding: Padding::default(),
                align: Align::Start,
                justify: Justify::Start,
            }),
        })
        .into_ir()
    }
}
