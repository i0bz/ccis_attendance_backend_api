use axum::Router;
use sea_orm::DatabaseConnection;

use crate::routes::{class::class_routes, students::student_routes};

mod class;
mod students;
mod error;


pub fn api_routes() -> Router<DatabaseConnection>
{
    Router::new()
    .nest("/class", class_routes())
    .nest("/students", student_routes())
}