use axum::{extract::State, http::StatusCode};
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbErr};
use std::time::Duration;
use tokio::time::{interval, timeout, MissedTickBehavior};
use tower_sessions::{Expiry, SessionManagerLayer, cookie};
use tower_sessions_sqlx_store::PostgresStore;

pub async fn connect_to_db(db_url: &str) -> Result<DatabaseConnection, DbErr> {
    let mut options = ConnectOptions::new(db_url);
    options
        .max_connections(15)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(30))
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(60))
        .max_lifetime(Duration::from_secs(300))
        .sqlx_logging(true);

    let db = Database::connect(options).await?;
    db.get_schema_registry("ccis_attendance::entities::*")
        .sync(&db)
        .await?;

    let auto_ping = std::env::var("AUTO_PING").unwrap_or_default().to_lowercase();


    if auto_ping == "yes".to_string() || auto_ping == "on".to_string() || auto_ping == "true".to_string() {
        let ping_db_connection = db.clone();
        tokio::spawn(async move {
            let mut timer = interval(Duration::from_hours(6));
            timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
            
            timer.tick().await;

            loop {
                timer.tick().await;
                match timeout(Duration::from_secs(5), ping_db_connection.execute_unprepared("SELECT 1 FROM students LIMIT 1")).await {
                    Ok(_) => {}
                    Err(_) => {}
                }
            }
        });
    }

    Ok(db)
}

pub async fn set_session_stores(db: DatabaseConnection) -> SessionManagerLayer<PostgresStore> {
    let session_store = PostgresStore::new(db.get_postgres_connection_pool().clone());

    session_store
        .migrate()
        .await
        .expect("Failed to create migrations on db you dipshit");

    SessionManagerLayer::new(session_store)
        .with_expiry(Expiry::OnInactivity(cookie::time::Duration::days(3)))
}

pub async fn db_check(State(state): State<DatabaseConnection>) -> StatusCode
{
    match timeout(Duration::from_secs(5), state.ping()).await {
        Ok(Ok(_)) => StatusCode::OK,
        Ok(Err(_)) | Err(_)=> StatusCode::SERVICE_UNAVAILABLE
    }
}