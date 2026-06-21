use std::time::Duration;

use iced::{Element, Subscription, time};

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
        Message::Tick(_) => match &mut app.screen {
            Screen::Timer(timer) => {
                if (timer.is_running) {
                    timer.elapsed_seconds += 1;
                }
            }
        },
        Message::Timer(timer_message) => match &mut app.screen {
            Screen::Timer(timer) => {
                timer.update(timer_message);
            }
        },
    }
}

/// Global view function that iced will call.
pub fn view(app: &App) -> Element<'_, Message> {
    use crate::presentation::layouts::dashboard::app_layout;

    let (content, active_header, active_sidebar) = match &app.screen {
        Screen::Timer(screen) => (screen.view().map(Message::Timer), "timer", "timer"),
    };
    app_layout(content, active_header)
}

pub fn subscription(app: &App) -> Subscription<Message> {
    match &app.screen {
        Screen::Timer(timer) if timer.is_running => {
            time::every(Duration::from_secs(1)).map(Message::Tick)
        }
        _ => Subscription::none(),
    }
}
