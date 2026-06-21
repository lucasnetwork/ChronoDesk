use crate::domain::entities::task::NewTask;

pub trait TaskRepository {
    fn create(&self, new_task: NewTask) -> Result<(), String>;
    fn list(&self) -> Result<Vec<NewTask>, String>;
}
