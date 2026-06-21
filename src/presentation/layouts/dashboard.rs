use crate::presentation::{message::Message, widgets::button::aside_button};
use iced::{
    Border, Color, Element, Font, Length, Padding,
    font::Weight,
    widget::{Space, button, column, container, row, rule, text},
};

pub fn app_layout<'a>(content: Element<'a, Message>, current_page: &str) -> Element<'a, Message> {
    column![
        container(row![
            // header_button("Dashboard".to_string(), current_page == "dashboard")
            //     .on_press(Message::GoToDashboard),
            // header_button("Products".to_string(), current_page == "products")
            //     .on_press(Message::GoToProductList),
            // header_button("Clients".to_string(), current_page == "clients")
            //     .on_press(Message::GoToProductList),
            // header_button("Suppliers".to_string(), current_page == "suppliers")
            //     .on_press(Message::GoToProductList),
        ])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(
                Color {
                    r: 0.03529412,
                    g: 0.03529412,
                    b: 0.043137255,
                    a: 1.0,
                }
                .into()
            ),
            ..Default::default()
        }),
        row![
            column![
                container(column![
                    column![
                        text("Management")
                            .color([1.0, 1.0, 1.0])
                            .font(Font {
                                weight: Weight::Bold,
                                ..Font::default()
                            })
                            .size(16),
                        text("Enterprise Resource").color([1.0, 1.0, 1.0]).size(14)
                    ]
                    .padding(Padding {
                        left: 16.0,
                        right: 16.0,
                        top: 0.0,
                        bottom: 32.0,
                    }),
                    aside_button("Timer".to_string(), current_page == "timer")
                        .on_press(Message::GoToTimer),
                ],)
                .padding(16)
                .height(Length::Fill)
                .width(256)
                .style(|_theme| container::Style {
                    background: Some(
                        Color {
                            r: 0.047,
                            g: 0.047,
                            b: 0.059,
                            a: 1.0,
                        }
                        .into()
                    ),
                    ..Default::default()
                })
            ],
            column![
                container(content)
                    .style(|_theme| {
                        container::Style {
                            background: Some(
                                Color {
                                    r: 0.051,
                                    g: 0.055,
                                    b: 0.078,
                                    a: 1.0,
                                }
                                .into(),
                            ),
                            ..Default::default()
                        }
                    })
                    .height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        ]
    ]
    .into()
}
