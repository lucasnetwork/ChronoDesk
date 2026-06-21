use std::sync::Arc;

use crate::{
    application::task::create_task_use_case::CreateTaskUseCase,
    domain::entities::task::NewTask,
    infrastructure::persistence::{sql_task_repository::SqliteTaskRepository, sqlite_connection},
    presentation::{message::Message, timer::message::TimerMessage, widgets::input::default_input},
};
use iced::{
    Border, Element, Length,
    border::Radius,
    widget::{button, column, container, row, svg, text},
};

#[derive(Default)]
pub struct TimerScreen {
    pub elapsed_seconds: u64,
    pub is_running: bool,
    pub descriptionTask: String,
}

fn format_time(total_seconds: u64) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

impl TimerScreen {
    pub fn update(&mut self, message: TimerMessage) {
        match message {
            TimerMessage::DescriptionTaskChanged(value) => {
                self.descriptionTask = value;
            }
            TimerMessage::ToggleTimer => {
                if (!&self.is_running) {
                    let conn = sqlite_connection::establish_connection()
                        .expect("Failed to connect to the database");
                    let repo = Arc::new(SqliteTaskRepository::new(conn));
                    let create_task_uc = CreateTaskUseCase::new(repo);
                    let task = NewTask {
                        description: Some(self.descriptionTask.to_string()),
                        start_time: chrono::Utc::now().timestamp(),
                        end_time: None,
                    };
                    let result = create_task_uc.execute(task);
                    match result {
                        Ok(_) => println!("Task created successfully"),
                        Err(e) => println!("Error creating task: {}", e),
                    }
                };
                self.is_running = !self.is_running;
            }
        }
    }

    pub fn view(&self) -> Element<TimerMessage> {
        let time = format_time(self.elapsed_seconds);
        let mut iconPlayButton = svg(svg::Handle::from_path("assets/icons/play.svg"))
            .width(16)
            .height(16);
        if (self.is_running) {
            iconPlayButton = svg(svg::Handle::from_path("assets/icons/pause.svg"))
                .width(16)
                .height(16);
        }
        column![
            row![
                default_input(
                    "What are you working on?",
                    "Task",
                    &self.descriptionTask,
                    TimerMessage::DescriptionTaskChanged
                ),
                row![
                    column![text(time).size(48),].spacing(16),
                    row![
                        button(iconPlayButton)
                            .on_press(TimerMessage::ToggleTimer)
                            .padding(16)
                            .style(|_theme, state| {
                                button::Style {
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
                            })
                    ]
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
