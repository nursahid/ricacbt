use serde::{Deserialize, Serialize};
use serde_json::Value;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct TestResult {
    pub id: i32,
    pub test_id: i32,
    pub student_id: i32,
    pub answers: Option<Value>, // JSON object with question_id -> answer mapping
    pub score: Option<f64>,
    pub started_at: Option<DateTime<Utc>>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub is_completed: bool,
}

#[derive(Debug, Deserialize)]
pub struct SubmitResultRequest {
    pub test_id: i32,
    pub student_id: i32,
    pub answers: Value,
}
