#[derive(Clone, Debug)]
pub struct Task {
    pub id: String,
    pub description: Option<String>,
    pub start_time: i64,
    pub end_time: Option<i64>,
}

pub struct NewTask {
    pub description: Option<String>,
    pub start_time: i64,
    pub end_time: Option<i64>,
}

pub struct UpdateTask {
    pub id: i64,
    pub description: Option<String>,
    pub start_time: Option<i64>,
    pub end_time: Option<i64>,
}
