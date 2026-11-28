use actix_web::{web, HttpResponse, Error};
use serde::{Deserialize, Serialize};
use deadpool_postgres::Pool;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize)]
pub struct Test {
    id: i32,
    subject_id: i32,
    title: String,
    description: Option<String>,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    duration_minutes: i32,
    total_questions: i32,
    is_published: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateTestRequest {
    subject_id: i32,
    created_by: i32,
    title: String,
    description: Option<String>,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    duration_minutes: i32,
    question_ids: Vec<i32>, // List of question IDs to include in test
}

pub async fn get_tests(
    pool: web::Data<Pool>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let rows = client
        .query(
            "SELECT id, subject_id, title, description, start_time, end_time, 
                    duration_minutes, total_questions, is_published 
             FROM tests ORDER BY start_time DESC",
            &[],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch tests")
        })?;

    let tests: Vec<Test> = rows.iter().map(|row| Test {
        id: row.get("id"),
        subject_id: row.get("subject_id"),
        title: row.get("title"),
        description: row.get("description"),
        start_time: row.get("start_time"),
        end_time: row.get("end_time"),
        duration_minutes: row.get("duration_minutes"),
        total_questions: row.get("total_questions"),
        is_published: row.get("is_published"),
    }).collect();

    Ok(HttpResponse::Ok().json(tests))
}

pub async fn create_test(
    pool: web::Data<Pool>,
    req: web::Json<CreateTestRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    // Insert test
    let result = client
        .execute(
            "INSERT INTO tests (subject_id, created_by, title, description, start_time, end_time, 
                              duration_minutes, total_questions, is_published) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, FALSE)",
            &[
                &req.subject_id,
                &req.created_by,
                &req.title,
                &req.description,
                &req.start_time,
                &req.end_time,
                &req.duration_minutes,
                &(req.question_ids.len() as i32),
            ],
        )
        .await;

    match result {
        Ok(_) => {
            // Get the last inserted test ID
            let test_row = client
                .query_opt(
                    "SELECT id FROM tests WHERE subject_id = $1 AND title = $2 ORDER BY created_at DESC LIMIT 1",
                    &[&req.subject_id, &req.title],
                )
                .await
                .map_err(|e| {
                    log::error!("Query error: {:?}", e);
                    actix_web::error::ErrorInternalServerError("Failed to fetch test")
                })?;

            if let Some(row) = test_row {
                let test_id: i32 = row.get("id");

                // Insert test questions
                for (idx, q_id) in req.question_ids.iter().enumerate() {
                    client
                        .execute(
                            "INSERT INTO test_questions (test_id, question_id, order_number, points) 
                             VALUES ($1, $2, $3, 10)",
                            &[&test_id, q_id, &((idx + 1) as i32)],
                        )
                        .await
                        .map_err(|e| {
                            log::error!("Insert question error: {:?}", e);
                        })
                        .ok();
                }

                return Ok(HttpResponse::Created().json(serde_json::json!({
                    "message": "Test created successfully",
                    "test_id": test_id
                })));
            }

            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Failed to retrieve created test"
            })))
        }
        Err(e) => {
            log::error!("Insert error: {:?}", e);
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Failed to create test"
            })))
        }
    }
}
