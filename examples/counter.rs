use alyx_core::executor::MemoryRenderer;
use alyx_core::ir::{Align, FlexDirection, FlexLayout, Justify, Layout, Padding, Size};
use alyx_runtime::{App, HeadlessRuntime};
use alyx_widgets::*;

#[derive(Clone)]
enum Msg {
    Increment,
    Reset,
}

fn main() {
    let mut runtime = HeadlessRuntime::new(
        DemoApp,
        Size {
            width: 320.0,
            height: 120.0,
        },
    );
    let mut renderer = MemoryRenderer::default();
    runtime.step(&mut renderer);
}

struct DemoApp;

impl App for DemoApp {
    type Message = Msg;
    type State = u32;

    fn initial_state(&self) -> Self::State {
        0
    }

    fn update(
        &self,
        state: &mut Self::State,
        message: Self::Message,
    ) -> Vec<alyx_runtime::Command<Self::Message>> {
        match message {
            Msg::Increment => {
                *state += 1;
                vec![alyx_runtime::Command::None]
            }
            Msg::Reset => {
                *state = 0;
                vec![alyx_runtime::Command::None]
            }
        }
    }

    fn view(&self, state: &Self::State) -> alyx_core::ir::IrNode<Self::Message> {
        let count_text = Widget::Text(TextWidget::new(format!("count: {state}")).size(120.0, 24.0));
        let button = Widget::Button(ButtonWidget {
            label: TextWidget::new("increment"),
            on_click: Some(Msg::Increment),
        });

        Widget::Container(ContainerWidget {
            children: vec![
                count_text,
                Widget::Spacer {
                    width: 0.0,
                    height: 8.0,
                },
                button,
                Widget::Spacer {
                    width: 0.0,
                    height: 8.0,
                },
                Widget::Button(ButtonWidget {
                    label: TextWidget::new("reset"),
                    on_click: Some(Msg::Reset),
                }),
            ],
            layout: Layout::Flex(FlexLayout {
                direction: FlexDirection::Column,
                gap: 6.0,
                padding: Padding {
                    left: 8.0,
                    top: 8.0,
                    right: 8.0,
                    bottom: 8.0,
                },
                align: Align::Start,
                justify: Justify::Start,
            }),
        })
        .into_ir()
    }
}
