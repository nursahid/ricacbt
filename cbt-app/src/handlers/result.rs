use actix_web::{web, HttpResponse, Error};
use serde::{Deserialize, Serialize};
use deadpool_postgres::Pool;
use serde_json::Value;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize)]
pub struct TestResult {
    id: i32,
    test_id: i32,
    student_id: i32,
    score: Option<f64>,
    started_at: Option<DateTime<Utc>>,
    submitted_at: Option<DateTime<Utc>>,
    is_completed: bool,
}

#[derive(Debug, Deserialize)]
pub struct SubmitResultRequest {
    test_id: i32,
    student_id: i32,
    answers: Value, // JSON object with question_id -> answer mapping
}

pub async fn submit_result(
    pool: web::Data<Pool>,
    req: web::Json<SubmitResultRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    // Get all questions for this test with their correct answers and points
    let rows = client
        .query(
            "SELECT tq.question_id, q.correct_answer, tq.points 
             FROM test_questions tq 
             JOIN questions q ON tq.question_id = q.id 
             WHERE tq.test_id = $1",
            &[&req.test_id],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch test questions")
        })?;

    // Calculate score
    let mut total_points = 0.0;
    let mut earned_points = 0.0;

    if let Value::Object(answers_map) = &req.answers {
        for row in &rows {
            let question_id: i32 = row.get("question_id");
            let correct_answer: Option<&str> = row.get("correct_answer");
            let points: i32 = row.get("points");

            total_points += points as f64;

            if let Some(ans_key) = correct_answer {
                // Check if student answered correctly
                let student_answer = answers_map
                    .get(&question_id.to_string())
                    .and_then(|v| v.as_str());

                if student_answer == Some(ans_key) {
                    earned_points += points as f64;
                }
            }
        }
    }

    let score = if total_points > 0.0 {
        (earned_points / total_points) * 100.0
    } else {
        0.0
    };

    // Insert or update result
    let existing = client
        .query_opt(
            "SELECT id FROM test_results WHERE test_id = $1 AND student_id = $2",
            &[&req.test_id, &req.student_id],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Database error")
        })?;

    match existing {
        Some(_) => {
            // Update existing result
            client
                .execute(
                    "UPDATE test_results 
                     SET answers = $1, score = $2, submitted_at = NOW(), is_completed = TRUE 
                     WHERE test_id = $3 AND student_id = $4",
                    &[&req.answers, &score, &req.test_id, &req.student_id],
                )
                .await
                .map_err(|e| {
                    log::error!("Update error: {:?}", e);
                    actix_web::error::ErrorInternalServerError("Failed to update result")
                })?;
        }
        None => {
            // Insert new result
            client
                .execute(
                    "INSERT INTO test_results (test_id, student_id, answers, score, started_at, submitted_at, is_completed) 
                     VALUES ($1, $2, $3, $4, NOW(), NOW(), TRUE)",
                    &[&req.test_id, &req.student_id, &req.answers, &score],
                )
                .await
                .map_err(|e| {
                    log::error!("Insert error: {:?}", e);
                    actix_web::error::ErrorInternalServerError("Failed to save result")
                })?;
        }
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Result submitted successfully",
        "score": score
    })))
}

pub async fn get_results(
    pool: web::Data<Pool>,
    path: web::Path<i32>,
) -> Result<HttpResponse, Error> {
    let test_id = path.into_inner();
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let rows = client
        .query(
            "SELECT tr.id, tr.test_id, tr.student_id, u.full_name, tr.score, 
                    tr.started_at, tr.submitted_at, tr.is_completed 
             FROM test_results tr 
             JOIN users u ON tr.student_id = u.id 
             WHERE tr.test_id = $1 
             ORDER BY tr.score DESC NULLS LAST",
            &[&test_id],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch results")
        })?;

    let results: Vec<TestResult> = rows.iter().map(|row| TestResult {
        id: row.get("id"),
        test_id: row.get("test_id"),
        student_id: row.get("student_id"),
        score: row.get("score"),
        started_at: row.get("started_at"),
        submitted_at: row.get("submitted_at"),
        is_completed: row.get("is_completed"),
    }).collect();

    Ok(HttpResponse::Ok().json(results))
}
