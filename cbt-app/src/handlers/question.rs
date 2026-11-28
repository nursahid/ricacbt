use actix_web::{web, HttpResponse, Error};
use serde::{Deserialize, Serialize};
use deadpool_postgres::Pool;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct Question {
    id: i32,
    subject_id: i32,
    question_text: String,
    question_type: String,
    difficulty: Option<String>,
    options: Option<Value>,
    correct_answer: Option<String>,
    explanation: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuestionRequest {
    subject_id: i32,
    created_by: i32,
    question_text: String,
    question_type: String, // multiple_choice, essay
    difficulty: Option<String>, // easy, medium, hard
    options: Option<Vec<String>>, // For multiple choice: ["A", "B", "C", "D"]
    correct_answer: Option<String>, // For multiple choice: "A", "B", etc.
    explanation: Option<String>,
}

pub async fn get_questions(
    pool: web::Data<Pool>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let rows = client
        .query(
            "SELECT id, subject_id, question_text, question_type, difficulty, 
                    options, correct_answer, explanation 
             FROM questions ORDER BY id DESC",
            &[],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch questions")
        })?;

    let questions: Vec<Question> = rows.iter().map(|row| Question {
        id: row.get("id"),
        subject_id: row.get("subject_id"),
        question_text: row.get("question_text"),
        question_type: row.get("question_type"),
        difficulty: row.get("difficulty"),
        options: row.get("options"),
        correct_answer: row.get("correct_answer"),
        explanation: row.get("explanation"),
    }).collect();

    Ok(HttpResponse::Ok().json(questions))
}

pub async fn create_question(
    pool: web::Data<Pool>,
    req: web::Json<CreateQuestionRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let options_json = match &req.options {
        Some(opts) => Some(serde_json::to_value(opts).unwrap_or(Value::Null)),
        None => None,
    };

    let result = client
        .execute(
            "INSERT INTO questions (subject_id, created_by, question_text, question_type, 
                                   difficulty, options, correct_answer, explanation) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            &[
                &req.subject_id,
                &req.created_by,
                &req.question_text,
                &req.question_type,
                &req.difficulty,
                &options_json,
                &req.correct_answer,
                &req.explanation,
            ],
        )
        .await;

    match result {
        Ok(_) => Ok(HttpResponse::Created().json(serde_json::json!({
            "message": "Question created successfully"
        }))),
        Err(e) => {
            log::error!("Insert error: {:?}", e);
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Failed to create question"
            })))
        }
    }
}
