mod application;
mod domain;
mod infrastructure;
mod presentation;

use presentation::app::route::{App, subscription, update, view};

fn main() -> iced::Result {
    iced::application(App::default, update, view)
        .title("ChronoDesk")
        .subscription(subscription)
        .run()
}
