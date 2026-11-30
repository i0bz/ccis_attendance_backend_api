use axum::{
    extract::{Request, Path, State},
    middleware::Next,
    response::Response,
    Json, 
    http::StatusCode
};
use sea_orm::{DatabaseConnection, EntityTrait};
use tower_sessions::Session;
use crate::entities;
use crate::dto;

#[derive(Debug, Clone)]
pub enum AuthIdentity
{
    Admin,
    Student { id: String}
}

pub async fn resolve_identity(session: Session,
                                mut request: Request,
                                next: Next 
                            ) ->
    Result<Response, StatusCode>
{
    let secret = std::env::var("ADMIN_KEY").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if let Some(header) = request.headers().get("X-Admin-Key")
        .and_then(|x| x.to_str().ok())
        {
            if header == secret
            {
                request.extensions_mut().insert(AuthIdentity::Admin);
                return Ok(next.run(request).await);
            }
        }
    
    let state: DatabaseConnection = request
        .extensions()
        .get::<DatabaseConnection>()
        .cloned()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let student_id: String = session
        .get("student_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

        let student_exists = entities::students::Entity::find_by_id(&student_id)
        .one(&state)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .is_some();

    if !student_exists {
        session.flush().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        return Err(StatusCode::UNAUTHORIZED);
    }

    request.extensions_mut()
        .insert(AuthIdentity::Student { id: student_id });

    Ok(next.run(request).await)
}

pub async fn require_admin (request: Request, next: Next) ->
    Result<Response, StatusCode>
{
    let identity = request.extensions().get();
    match identity {
        Some(AuthIdentity::Admin) => Ok(next.run(request).await),
        Some(AuthIdentity::Student { .. }) => Err(StatusCode::FORBIDDEN),
        None => Err(StatusCode::UNAUTHORIZED)
    }
}

pub async fn require_admin_or_self(Path(target_id): Path<String>,
                                    request: Request,
                                    next: Next,
                                ) -> 
    Result<Response, StatusCode> 
{
    let identity = request.extensions().get();

    match identity {
        Some(AuthIdentity::Admin) => Ok(next.run(request).await),
        Some(AuthIdentity::Student { id }) if *id == target_id => Ok(next.run(request).await),
        Some(AuthIdentity::Student { .. }) => Err(StatusCode::FORBIDDEN),
        None => Err(StatusCode::UNAUTHORIZED),
    }
}

pub async fn login(State(state): State<DatabaseConnection>, 
                    session: Session,
                    Json(payload): Json<dto::LoginModel>
                ) ->
    Result<StatusCode, StatusCode>
{
    let student = entities::students::Entity::find_by_id(&payload.id)
        .one(&state)
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let valid = bcrypt::verify(payload.password, &student.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !valid
    {
        return Err(StatusCode::UNAUTHORIZED);
    }

    session.cycle_id()
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    session.insert("student_id", payload.id)
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}