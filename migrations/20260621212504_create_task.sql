-- Add migration script here
-- Add migration script here
CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY,
    description TEXT,
    start_time INTEGER NOT NULL,
    end_time INTEGER NULL
);
