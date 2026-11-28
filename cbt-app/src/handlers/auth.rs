use actix_web::{web, HttpResponse, Error};
use serde::{Deserialize, Serialize};
use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, Header, Algorithm, EncodingKey};
use chrono::{Utc, Duration};
use deadpool_postgres::Pool;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    token: String,
    user_id: i32,
    role: String,
    full_name: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    school_id: Option<i32>,
    username: String,
    password: String,
    full_name: String,
    role: String, // admin, teacher, student
    email: Option<String>,
}

pub async fn login(
    pool: web::Data<Pool>,
    jwt_secret: web::Data<String>,
    req: web::Json<LoginRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let row = client
        .query_opt(
            "SELECT id, password_hash, role, full_name FROM users WHERE username = $1 AND is_active = TRUE",
            &[&req.username],
        )
        .await
        .map_err(|e| {
            log::error!("Query error: {:?}", e);
            actix_web::error::ErrorInternalServerError("Database error")
        })?;

    match row {
        Some(user_row) => {
            let password_hash: &str = user_row.get("password_hash");
            let valid_password = verify(&req.password, password_hash).unwrap_or(false);

            if !valid_password {
                return Ok(HttpResponse::Unauthorized().json(serde_json::json!({
                    "error": "Invalid credentials"
                })));
            }

            let user_id: i32 = user_row.get("id");
            let role: String = user_row.get("role");
            let full_name: String = user_row.get("full_name");

            // Create JWT token
            let claims = serde_json::json!({
                "sub": user_id,
                "role": role,
                "exp": (Utc::now() + Duration::hours(24)).timestamp(),
            });

            let token = encode(
                &Header::new(Algorithm::HS256),
                &claims,
                &EncodingKey::from_secret(jwt_secret.as_bytes()),
            )
            .map_err(|e| {
                log::error!("JWT encoding error: {:?}", e);
                actix_web::error::ErrorInternalServerError("Token generation failed")
            })?;

            Ok(HttpResponse::Ok().json(LoginResponse {
                token,
                user_id,
                role,
                full_name,
            }))
        }
        None => Ok(HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid credentials"
        }))),
    }
}

pub async fn register(
    pool: web::Data<Pool>,
    req: web::Json<RegisterRequest>,
) -> Result<HttpResponse, Error> {
    let client = pool.get().await.map_err(|e| {
        log::error!("Failed to get connection from pool: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    let password_hash = hash(&req.password, DEFAULT_COST).map_err(|e| {
        log::error!("Password hashing error: {:?}", e);
        actix_web::error::ErrorInternalServerError("Registration failed")
    })?;

    let result = client
        .execute(
            "INSERT INTO users (school_id, username, password_hash, full_name, role, email) 
             VALUES ($1, $2, $3, $4, $5, $6)",
            &[
                &req.school_id,
                &req.username,
                &password_hash,
                &req.full_name,
                &req.role,
                &req.email,
            ],
        )
        .await;

    match result {
        Ok(_) => Ok(HttpResponse::Created().json(serde_json::json!({
            "message": "User registered successfully"
        }))),
        Err(e) => {
            log::error!("Insert error: {:?}", e);
            Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Registration failed. Username may already exist."
            })))
        }
    }
}
