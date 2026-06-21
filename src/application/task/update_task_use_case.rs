use std::sync::Arc;

use crate::domain::repositories::task_repository::TaskRepository;

pub struct UpdateTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl UpdateTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, task: crate::domain::entities::task::UpdateTask) -> Result<(), String> {
        println!("task saved");
        let result = &self.repository.update(task);
        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}
