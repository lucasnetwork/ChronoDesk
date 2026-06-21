use std::sync::Arc;

use crate::domain::repositories::task_repository::TaskRepository;

pub struct ListTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl ListTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> Result<Vec<crate::domain::entities::task::NewTask>, String> {
        let result = self.repository.list();
        match result {
            Ok(tasks) => Ok(tasks),
            Err(e) => Err(e.to_string()),
        }
    }
}
