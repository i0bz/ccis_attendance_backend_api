use axum::{Router, middleware, routing::post};
use sea_orm::DatabaseConnection;

use crate::routes::{
    attendance::attendance_routes,
    auth::{login, resolve_identity},
    class::class_routes,
    events::event_routes,
    org_positions::org_position_routes,
    organizations::organization_routes,
    students::student_routes,
};

mod attendance;
mod auth;
mod class;
mod error;
mod events;
mod org_positions;
mod organizations;
mod students;

pub fn api_routes(db: DatabaseConnection) -> Router<DatabaseConnection> {
    let protected_routes = Router::new()
        .nest("/class", class_routes())
        .nest("/students", student_routes())
        .nest("/events", event_routes())
        .nest("/organizations", organization_routes())
        .nest("/positions", org_position_routes())
        .nest("/attendance", attendance_routes())
        .route_layer(middleware::from_fn_with_state(db, resolve_identity));

    Router::new()
        .route("/login", post(login))
        .merge(protected_routes)
}
