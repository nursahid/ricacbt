use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct Question {
    pub id: i32,
    pub subject_id: i32,
    pub created_by: Option<i32>,
    pub question_text: String,
    pub question_type: String, // multiple_choice, essay
    pub difficulty: Option<String>, // easy, medium, hard
    pub options: Option<Value>, // JSON array of options
    pub correct_answer: Option<String>,
    pub explanation: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuestionRequest {
    pub subject_id: i32,
    pub created_by: i32,
    pub question_text: String,
    pub question_type: String,
    pub difficulty: Option<String>,
    pub options: Option<Vec<String>>,
    pub correct_answer: Option<String>,
    pub explanation: Option<String>,
}
