-- Add migration script here
-- Add migration script here
CREATE TABLE tasks (
    id INTEGER PRIMARY KEY,
    description TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME NULL
);
