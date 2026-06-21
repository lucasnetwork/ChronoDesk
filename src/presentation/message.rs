use std::time::Instant;

use crate::presentation::timer::message::TimerMessage;

#[derive(Debug, Clone)]
pub enum Message {
    GoToTimer,
    Tick(Instant),
    // ToggleTimer,
    Timer(TimerMessage),
}
