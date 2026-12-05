use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use std::time::Duration;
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
