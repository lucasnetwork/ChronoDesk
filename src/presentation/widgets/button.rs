use iced::{
    Border, Color, Element, Font, Length, Padding,
    border::Radius,
    font::Weight,
    widget::{Button, Space, button, column, container, row, text},
};

pub fn aside_button<'a, Message: Clone + 'a>(title: String, selected: bool) -> Button<'a, Message> {
    let mut color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    let mut background_color = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    if selected {
        color = Color {
            r: 0.8392157,
            g: 0.8901961,
            b: 1.0,
            a: 1.0,
        };
        background_color = Color {
            r: 0x31_u32 as f32 / 255.0,
            g: 0x35_u32 as f32 / 255.0,
            b: 0x3C_u32 as f32 / 255.0,
            a: 0.2,
        };
    };

    button(row![text(title).color(color)].padding(Padding {
        left: 16.0,
        right: 16.0,
        top: 8.0,
        bottom: 8.0,
    }))
    .width(Length::Fill)
    .style(move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered => Some(
                Color {
                    r: 0.0941,
                    g: 0.0941,
                    b: 0.1059,
                    a: 1.0,
                }
                .into(),
            ),

            _ => Some(background_color.into()),
        },

        border: Border {
            width: 0.0,
            color: Color {
                r: 0.1529,
                g: 0.1529,
                b: 0.1647,
                a: 1.0,
            },
            radius: Radius {
                bottom_left: 8.0,
                bottom_right: 8.0,
                top_left: 8.0,
                top_right: 8.0,
            },
            ..Default::default()
        },
        text_color: Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        },
        ..Default::default()
    })
}
