use crate::dto;
use crate::entities;
use crate::routes::error::ErrorResponse;
use axum::{
    Json,
    extract::{Path, Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use sea_orm::{DatabaseConnection, EntityTrait};
use tower_sessions::Session;

#[derive(Debug, Clone)]
pub enum AuthIdentity {
    Admin,
    Student { id: String },
}

pub async fn resolve_identity(
    State(state): State<DatabaseConnection>,
    session: Session,
    mut request: Request,
    next: Next,
) -> Result<Response, ErrorResponse> {
    let secret = std::env::var("ADMIN_KEY").map_err(|_| ErrorResponse::InternalError)?;
    if let Some(header) = request
        .headers()
        .get("X-Admin-Key")
        .and_then(|x| x.to_str().ok())
        && header == secret
    {
        request.extensions_mut().insert(AuthIdentity::Admin);
        return Ok(next.run(request).await);
    }

    let student_id: String = session
        .get("student_id")
        .await
        .map_err(|_| ErrorResponse::InternalError)?
        .ok_or(ErrorResponse::Unauthorized)?;

    let student_exists = entities::students::Entity::find_by_id(&student_id)
        .one(&state)
        .await
        .map_err(|_| ErrorResponse::InternalError)?
        .is_some();

    if !student_exists {
        session
            .flush()
            .await
            .map_err(|_| ErrorResponse::InternalError)?;
        return Err(ErrorResponse::Unauthorized);
    }

    request
        .extensions_mut()
        .insert(AuthIdentity::Student { id: student_id });

    Ok(next.run(request).await)
}

pub async fn require_admin(request: Request, next: Next) -> Result<Response, ErrorResponse> {
    let identity = request.extensions().get();
    match identity {
        Some(AuthIdentity::Admin) => Ok(next.run(request).await),
        Some(AuthIdentity::Student { .. }) => Err(ErrorResponse::Forbidden),
        None => Err(ErrorResponse::Unauthorized),
    }
}

pub async fn require_admin_or_self(
    Path(target_id): Path<String>,
    request: Request,
    next: Next,
) -> Result<Response, ErrorResponse> {
    let identity = request.extensions().get();

    match identity {
        Some(AuthIdentity::Admin) => Ok(next.run(request).await),
        Some(AuthIdentity::Student { id }) if *id == target_id => Ok(next.run(request).await),
        Some(AuthIdentity::Student { .. }) => Err(ErrorResponse::Forbidden),
        None => Err(ErrorResponse::Unauthorized),
    }
}

pub async fn login(
    State(state): State<DatabaseConnection>,
    session: Session,
    Json(payload): Json<dto::LoginModel>,
) -> Result<StatusCode, ErrorResponse> {
    let student = entities::students::Entity::find_by_id(&payload.id)
        .one(&state)
        .await
        .map_err(|_| ErrorResponse::InternalError)?
        .ok_or(ErrorResponse::Unauthorized)?;

    let valid = bcrypt::verify(payload.password, &student.password_hash)
        .map_err(|_| ErrorResponse::InternalError)?;

    if !valid {
        return Err(ErrorResponse::Unauthorized);
    }

    session
        .cycle_id()
        .await
        .map_err(|_| ErrorResponse::InternalError)?;

    session
        .insert("student_id", payload.id)
        .await
        .map_err(|_| ErrorResponse::InternalError)?;

    Ok(StatusCode::OK)
}
