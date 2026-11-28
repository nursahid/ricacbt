use deadpool_postgres::{Config, Runtime, Pool};
use tokio_postgres::NoTls;

pub async fn create_pool(database_url: &str) -> Result<Pool, Box<dyn std::error::Error>> {
    let mut cfg = Config::new();
    
    // Parse DATABASE_URL format: postgres://user:password@host:port/dbname
    let url = database_url.trim_start_matches("postgres://");
    let parts: Vec<&str> = url.splitn(2, '@').collect();
    
    if parts.len() == 2 {
        let user_pass: Vec<&str> = parts[0].splitn(2, ':').collect();
        let host_db: Vec<&str> = parts[1].splitn(2, '/').collect();
        
        if user_pass.len() >= 1 {
            cfg.user = Some(user_pass[0].to_string());
        }
        if user_pass.len() >= 2 {
            cfg.password = Some(user_pass[1].to_string());
        }
        
        if host_db.len() >= 1 {
            let host_port: Vec<&str> = host_db[0].splitn(2, ':').collect();
            cfg.host = Some(host_port[0].to_string());
            if host_port.len() >= 2 {
                cfg.port = host_port[1].parse::<u16>().ok();
            }
        }
        
        if host_db.len() >= 2 {
            cfg.dbname = Some(host_db[1].to_string());
        }
    }

    let pool = cfg.create_pool(Some(Runtime::Tokio1), NoTls)?;
    Ok(pool)
}
