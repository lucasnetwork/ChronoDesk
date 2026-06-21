use std::sync::Arc;

use crate::domain::repositories::task_repository::TaskRepository;

pub struct CreateTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl CreateTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, task: crate::domain::entities::task::NewTask) -> Result<(), String> {
        println!("task saved");
        let result = &self.repository.create(task);
        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}
