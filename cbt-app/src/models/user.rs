use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub school_id: Option<i32>,
    pub username: String,
    pub full_name: String,
    pub role: String, // admin, teacher, student
    pub email: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub school_id: Option<i32>,
    pub username: String,
    pub password: String,
    pub full_name: String,
    pub role: String,
    pub email: Option<String>,
}
