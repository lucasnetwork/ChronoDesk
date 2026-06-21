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
    fn create(&self, task: NewTask) -> Result<i64, String> {
        self.conn
            .execute(
                "INSERT INTO tasks (description,start_time) VALUES (?1, ?2)",
                params![task.description, task.start_time],
            )
            .map_err(|e| e.to_string())?;
        let id = self.conn.last_insert_rowid();

        Ok(id)
    }

    fn update(&self, task: crate::domain::entities::task::UpdateTask) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE tasks
                 SET start_time = COALESCE(?1, start_time),
                     end_time = COALESCE(?2, end_time)
                 WHERE id = ?3",
                params![task.start_time, task.end_time, task.id],
            )
            .map_err(|e| e.to_string())?;

        Ok(())
    }
    fn list(&self) -> Result<Vec<NewTask>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT description, start_time, end_time FROM tasks")
            .map_err(|e| e.to_string())?;

        let task_iter = stmt
            .query_map([], |row| {
                Ok(NewTask {
                    description: row.get(0)?,
                    start_time: row.get(1)?,
                    end_time: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut tasks = Vec::new();
        for task in task_iter {
            tasks.push(task.map_err(|e| e.to_string())?);
        }

        Ok(tasks)
    }
}
