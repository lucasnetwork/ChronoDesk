mod presentation;
use presentation::app::route::{update, view};

fn main() -> iced::Result {
    println!("Hello, world!");

    iced::run(update, view)
}
