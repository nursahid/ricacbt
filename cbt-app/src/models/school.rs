use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct School {
    pub id: i32,
    pub foundation_id: Option<i32>,
    pub name: String,
    pub level: String, // SD, SMP, SMA, PT
    pub npsn: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSchoolRequest {
    pub foundation_id: Option<i32>,
    pub name: String,
    pub level: String,
    pub npsn: Option<String>,
    pub address: Option<String>,
}
