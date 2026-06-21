use crate::presentation::{message::Message, widgets::input::default_input};
use iced::{
    Border, Element, Length,
    border::Radius,
    widget::{Space, column, container, row, svg, text, text_input},
};

#[derive(Default)]
pub struct TimerScreen {}

impl TimerScreen {
    pub fn view(&self) -> Element<Message> {
        let play_icon = svg(svg::Handle::from_path("assets/icons/play.svg"))
            .width(16)
            .height(16);
        column![
            row![
                default_input("What are you working on?", "Task", "", |_| {
                    Message::GoToTimer
                }),
                row![
                    column![text("00:00:00").size(48),].spacing(16),
                    row![container(play_icon).padding(16).style(|_theme| {
                        container::Style {
                            background: Some(
                                iced::Color {
                                    r: 1.0,
                                    g: 1.0,
                                    b: 1.0,
                                    a: 1.0,
                                }
                                .into(),
                            ),
                            border: Border {
                                width: 0.0,
                                radius: Radius {
                                    top_left: 32.0,
                                    top_right: 32.0,
                                    bottom_left: 32.0,
                                    bottom_right: 32.0,
                                },
                                ..Default::default()
                            },
                            ..Default::default()
                        }
                    })]
                ]
                .spacing(16)
            ]
            .width(Length::Fill)
            .spacing(16),
            row![].spacing(16)
        ]
        .padding(32)
        .into()
    }
}
