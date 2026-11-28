use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Class {
    pub id: i32,
    pub school_id: Option<i32>,
    pub name: String,
    pub grade: String,
    pub academic_year: String,
    pub teacher_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateClassRequest {
    pub school_id: Option<i32>,
    pub name: String,
    pub grade: String,
    pub academic_year: String,
    pub teacher_id: Option<i32>,
}
