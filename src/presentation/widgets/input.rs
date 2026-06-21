use iced::{
    Border, Color,
    border::Radius,
    widget::{Container, TextInput, column, container, text, text_input},
};

pub fn default_input<'a, Message: Clone + 'a, F>(
    placeholder: &str,
    label: &str,
    value: &str,
    on_input: F,
) -> Container<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(String) -> Message + 'a,
{
    container(
        column![
            text(label.to_string())
                .color(Color {
                    r: 113.0 / 255.0,
                    g: 113.0 / 255.0,
                    b: 122.0 / 255.0,
                    a: 1.0,
                })
                .size(12),
            text_input(placeholder, value)
                .on_input(on_input)
                .size(16)
                .padding(10)
                .style(|_theme, status| text_input::Style {
                    background: Color {
                        r: 0.0588,
                        g: 0.0588,
                        b: 0.0706,
                        a: 1.0,
                    }
                    .into(),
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

                    icon: Color {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0,
                    },
                    placeholder: Color {
                        r: 0.6,
                        g: 0.6,
                        b: 0.6,
                        a: 1.0,
                    },
                    value: Color {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0,
                    },
                    selection: Color {
                        r: 0.6549,
                        g: 0.5451,
                        b: 0.9804,
                        a: 0.4,
                    },
                })
        ]
        .spacing(8),
    )
}
