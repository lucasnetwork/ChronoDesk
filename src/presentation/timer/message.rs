#[derive(Debug, Clone)]
pub enum TimerMessage {
    DescriptionTaskChanged(String),
    ToggleTimer,
    LoadTasks,
}
