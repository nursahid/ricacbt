use actix_web::{web, App, HttpServer, HttpResponse};
use dotenv::dotenv;
use env_logger;
use std::io::Error;
use deadpool_postgres::{Config, Runtime, Pool};
use tokio_postgres::NoTls;

mod models;
mod database;
mod handlers;
mod middleware;

#[actix_web::main]
async fn main() -> Result<(), Error> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let server_host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let server_port: u16 = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("SERVER_PORT must be a valid number");

    // Database pool
    let mut cfg = Config::new();
    cfg.dbname = Some(db_url.split('/').last().unwrap_or("").to_string());
    cfg.user = Some(db_url.split('@').next().unwrap_or("").split(':').next().unwrap_or("").to_string());
    cfg.password = Some(db_url.split(':').nth(2).unwrap_or("").split('@').next().unwrap_or("").to_string());
    cfg.host = Some(db_url.split('@').last().unwrap_or("").split(':').next().unwrap_or("").to_string());
    cfg.port = db_url.rsplit(':').next().and_then(|s| s.parse::<u16>().ok());
    
    let pool = cfg.create_pool(Some(Runtime::Tokio1), NoTls).expect("Failed to create pool");

    log::info!("Starting CBT Application on {}:{}", server_host, server_port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(jwt_secret.clone()))
            .wrap(actix_web::middleware::Logger::default())
            .service(
                web::scope("/api/auth")
                    .route("/login", web::post().to(handlers::auth::login))
                    .route("/register", web::post().to(handlers::auth::register))
            )
            .service(
                web::scope("/api/schools")
                    .route("", web::get().to(handlers::school::get_schools))
                    .route("", web::post().to(handlers::school::create_school))
            )
            .service(
                web::scope("/api/tests")
                    .route("", web::get().to(handlers::test::get_tests))
                    .route("", web::post().to(handlers::test::create_test))
            )
            .service(
                web::scope("/api/questions")
                    .route("", web::get().to(handlers::question::get_questions))
                    .route("", web::post().to(handlers::question::create_question))
            )
            .service(
                web::scope("/api/results")
                    .route("/submit", web::post().to(handlers::result::submit_result))
                    .route("/{test_id}", web::get().to(handlers::result::get_results))
            )
            .route("/health", web::get().to(|| async { HttpResponse::Ok().body("OK") }))
    })
    .bind(format!("{}:{}", server_host, server_port))?
    .run()
    .await
}
