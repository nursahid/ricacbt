use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Subject {
    pub id: i32,
    pub school_id: Option<i32>,
    pub name: String,
    pub code: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSubjectRequest {
    pub school_id: Option<i32>,
    pub name: String,
    pub code: Option<String>,
}
