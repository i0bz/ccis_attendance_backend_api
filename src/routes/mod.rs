use axum::{Router, middleware, routing::get};
use sea_orm::DatabaseConnection;

use crate::routes::{attendance::attendance_routes, auth::{login, resolve_identity}, class::class_routes, events::event_routes, students::student_routes};

mod class;
mod students;
mod error;
mod events;
mod attendance;
mod auth;


pub fn api_routes() -> Router<DatabaseConnection>
{
    Router::new()
        .route("/login", get(login))
        .nest("/class", class_routes())
        .nest("/students", student_routes())
        .nest("/events", event_routes())
        .nest("/attendance", attendance_routes())
        .route_layer(middleware::from_fn(resolve_identity))
}