use axum::Router;
use sea_orm::DatabaseConnection;

use crate::routes::{attendance::attendance_routes, class::class_routes, events::event_routes, students::student_routes};

mod class;
mod students;
mod error;
mod events;
mod attendance;


pub fn api_routes() -> Router<DatabaseConnection>
{
    Router::new()
    .nest("/class", class_routes())
    .nest("/students", student_routes())
    .nest("/events", event_routes())
    .nest("/attendance", attendance_routes())
}