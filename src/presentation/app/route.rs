use iced::Element;

use crate::presentation::{message::Message, timer::view::TimerScreen};
pub struct App {
    pub screen: Screen,
}

pub enum Screen {
    Timer(TimerScreen),
}

impl Default for App {
    fn default() -> Self {
        Self {
            screen: Screen::Timer(TimerScreen::default()),
        }
    }
}

/// Global update function that iced will call.
pub fn update(app: &mut App, message: Message) {
    println!("update called");

    match message {
        Message::GoToTimer => {
            println!("update called");
            app.screen = Screen::Timer(TimerScreen::default());
        }
    }
}

/// Global view function that iced will call.
pub fn view(app: &App) -> Element<'_, Message> {
    use crate::presentation::layouts::dashboard::app_layout;

    let (content, active_header, active_sidebar) = match &app.screen {
        Screen::Timer(screen) => (screen.view(), "timer", "timer"),
    };
    app_layout(content, active_header)
}
