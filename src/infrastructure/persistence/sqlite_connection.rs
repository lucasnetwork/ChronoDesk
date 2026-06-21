use rusqlite::{Connection, Result};

pub fn establish_connection() -> Result<Connection> {
    let conn = Connection::open("my_database.db")?;
    conn.execute_batch(include_str!(
        "../../../migrations/20260621212504_create_task.sql"
    ))?;
    Ok(conn)
}
