use crate::domain::entities::task::{NewTask, UpdateTask};

pub trait TaskRepository {
    fn create(&self, new_task: NewTask) -> Result<i64, String>;
    fn list(&self) -> Result<Vec<NewTask>, String>;
    fn update(&self, task: UpdateTask) -> Result<(), String>;
}
