use actix_web::{web, HttpResponse, Error};
use serde::{Deserialize, Serialize};
use deadpool_postgres::Pool;

#[derive(Debug, Serialize)]
pub struct School {
    id: i32,
    name: String,
    level: String,
    npsn: Option<String>,
    address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSchoolRequest {
    foundation_id: Option<i32>,
    name: String,
    level: String, // SD, SMP, SMA, PT
    npsn: Option<String>,
    address: Option<String>,
}

pub async fn get_schools(
    pool: web::Data<Pool>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let rows = client
        .query(
            "SELECT id, name, level, npsn, address FROM schools ORDER BY id",
            &[],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch schools")
        })?;

    let schools: Vec<School> = rows.iter().map(|row| School {
        id: row.get("id"),
        name: row.get("name"),
        level: row.get("level"),
        npsn: row.get("npsn"),
        address: row.get("address"),
    }).collect();

    Ok(HttpResponse::Ok().json(schools))
}

pub async fn create_school(
    pool: web::Data<Pool>,
    req: web::Json<CreateSchoolRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let result = client
        .execute(
            "INSERT INTO schools (foundation_id, name, level, npsn, address) 
             VALUES ($1, $2, $3, $4, $5)",
            &[
                &req.foundation_id,
                &req.name,
                &req.level,
                &req.npsn,
                &req.address,
            ],
        )
        .await;

    match result {
        Ok(_) => Ok(HttpResponse::Created().json(serde_json::json!({
            "message": "School created successfully"
        }))),
        Err(e) => {
            log::error!("Insert error: {:?}", e);
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Failed to create school"
            })))
        }
    }
}
