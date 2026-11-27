use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};


pub async fn connect_to_db(db_url: &str) -> Result<DatabaseConnection, DbErr>
{
    let mut options = ConnectOptions::new(db_url);
    options.max_connections(100)
    .min_connections(5)
    .connect_timeout(Duration::from_secs(8))
    .acquire_timeout(Duration::from_secs(8))
    .idle_timeout(Duration::from_secs(60))
    .max_lifetime(Duration::from_secs(300))
    .sqlx_logging(false);

    let db = Database::connect(options).await?;
    db.get_schema_registry("ccis_attendance::entities::*").sync(&db).await?;
    Ok(db)
}