use rusqlite::{Connection, params};

use crate::domain::{entities::task::NewTask, repositories::task_repository::TaskRepository};

pub struct SqliteTaskRepository {
    conn: Connection,
}

impl SqliteTaskRepository {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn create(&self, task: NewTask) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO tasks (description,start_time) VALUES (?1, ?2)",
                params![task.description, task.start_time],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
