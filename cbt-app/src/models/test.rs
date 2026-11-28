use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct Test {
    pub id: i32,
    pub subject_id: i32,
    pub created_by: Option<i32>,
    pub title: String,
    pub description: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub duration_minutes: i32,
    pub total_questions: i32,
    pub is_published: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateTestRequest {
    pub subject_id: i32,
    pub created_by: i32,
    pub title: String,
    pub description: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub duration_minutes: i32,
    pub question_ids: Vec<i32>,
}
