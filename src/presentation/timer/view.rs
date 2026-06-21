use std::sync::Arc;

use crate::{
    application::task::{
        create_task_use_case::CreateTaskUseCase, list_task_use_case::ListTaskUseCase,
        update_task_use_case::UpdateTaskUseCase,
    },
    domain::entities::task::{NewTask, UpdateTask},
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
    pub current_task_id: Option<i64>,
    pub descriptionTask: String,
    pub tasks: Vec<NewTask>,
}

fn format_time(total_seconds: u64) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

fn format_date(timestamp: i64) -> String {
    chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|date| date.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_else(|| "Invalid date".to_string())
}

impl TimerScreen {
    pub fn new() -> Self {
        let mut screen = Self::default();

        if let Err(e) = screen.load_tasks() {
            println!("Error loading tasks: {}", e);
        }
        println!("TimerScreen initialized with {} tasks", screen.tasks.len());

        screen
    }
    fn load_tasks(&mut self) -> Result<(), String> {
        let conn =
            sqlite_connection::establish_connection().expect("Failed to connect to the database");
        let repo = Arc::new(SqliteTaskRepository::new(conn));
        let list_task_uc = ListTaskUseCase::new(repo);
        let result = list_task_uc.execute();
        self.tasks = result?;
        Ok(())
    }
    pub fn update(&mut self, message: TimerMessage) {
        match message {
            TimerMessage::DescriptionTaskChanged(value) => {
                self.descriptionTask = value;
            }
            TimerMessage::LoadTasks => {
                if let Err(e) = self.load_tasks() {
                    println!("Error loading tasks: {}", e);
                }
            }
            TimerMessage::ToggleTimer => {
                let conn = sqlite_connection::establish_connection()
                    .expect("Failed to connect to the database");
                let repo = Arc::new(SqliteTaskRepository::new(conn));
                if (!&self.is_running) {
                    let create_task_uc = CreateTaskUseCase::new(repo);
                    let task = NewTask {
                        description: Some(self.descriptionTask.to_string()),
                        start_time: chrono::Utc::now().timestamp(),
                        end_time: None,
                    };
                    let result = create_task_uc.execute(task);
                    match result {
                        Ok(id) => {
                            println!("Task created successfully");

                            // Reload list after creating task
                            if let Err(e) = self.load_tasks() {
                                println!("Error loading tasks: {}", e);
                            }
                            self.is_running = !self.is_running;
                            self.current_task_id = Some(id);
                        }
                        Err(e) => println!("Error creating task: {}", e),
                    }
                } else {
                    if (self.current_task_id.is_none()) {
                        println!("No current task to update");
                        return;
                    }
                    let update_task_uc = UpdateTaskUseCase::new(repo);
                    let task = UpdateTask {
                        description: Some(self.descriptionTask.to_string()),
                        start_time: None,
                        end_time: Some(chrono::Utc::now().timestamp()),
                        id: self.current_task_id.unwrap(),
                    };
                    let result = update_task_uc.execute(task);
                    match result {
                        Ok(_) => {
                            println!("Task updated successfully");

                            // Reload list after creating task
                            if let Err(e) = self.load_tasks() {
                                println!("Error loading tasks: {}", e);
                            }
                        }
                        Err(e) => println!("Error creating task: {}", e),
                    }
                    self.is_running = !self.is_running;
                    self.current_task_id = None;
                    self.elapsed_seconds = 0;
                }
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
            row![].spacing(16),
            text("Task History").size(24),
            column(
                self.tasks
                    .iter()
                    .map(|task| {
                        let description = task.description.as_deref().unwrap_or("No description");

                        let date = format_date(task.start_time);
                        let mut end_date = "".to_string();
                        if task.end_time != None {
                            end_date = format_date(task.end_time.unwrap());
                        }
                        println!("Task: {}, Start: {}, End: {}", description, date, end_date);

                        row![text(description), text(date), text(end_date)]
                            .spacing(16)
                            .into()
                    })
                    .collect::<Vec<Element<TimerMessage>>>()
            )
        ]
        .padding(32)
        .into()
    }
}
