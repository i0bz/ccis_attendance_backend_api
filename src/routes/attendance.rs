use axum::{
    Json, 
    Router, 
    extract::{OriginalUri, Path, State}, 
    http::StatusCode, routing::{get, post, put}, 
    middleware,
    Extension
};
use sea_orm::{IntoActiveModel, Set, TransactionTrait, entity::prelude::*};
use crate::{dto, dto::*};
use crate::entities;
use super::error::db_err;
use super::auth::*;


pub fn attendance_routes() -> Router<DatabaseConnection>
{
    let admin_only = Router::new()
        .route("/", post(create_sheet))
        .route("/{id}", put(update_sheet).delete(delete_sheet))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/", get(list_sheets))
        .route("/{id}", get(get_sheet))
        .route("/attend", post(attend));

    Router::new()
        .merge(admin_only)
        .merge(normal_routes)
}


async fn attend(State(state): State<DatabaseConnection>,
                Extension(identity): Extension<AuthIdentity>,
                Json(mut payload): Json<CreateAttendanceLogModel>) ->
    Result<StatusCode, (StatusCode, String)>
{   
    match identity {
        AuthIdentity::Student { id } => { payload.student_id = id; }
        AuthIdentity::Admin => {}
    }


    entities::attendance_logs::ActiveModel 
    {
        student_id: Set(payload.student_id),
        attendance_id: Set(payload.attendance_id),
        sent_at: Set(payload.sent_at),
        received_at: Set(payload.received_at),
        ..Default::default()
    }.insert(&state)
    .await.map_err(db_err)?;

    Ok(StatusCode::CREATED)
}



async fn list_sheets(State(state): State<DatabaseConnection>) -> 
    Result<(StatusCode, Json<Vec<dto::AttendanceSheetDetailModel>>), (StatusCode, String)>
{
    let sheets = entities::attendance_sheets::Entity::find()
        .all(&state)
        .await.map_err(db_err)?;

    let dtos: Vec<AttendanceSheetDetailModel> = sheets
        .into_iter()
        .map(Into::into)
        .collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn delete_sheet(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) -> 
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin()
        .await
        .map_err(db_err)?;

    if let Some(model) = entities::attendance_sheets::Entity::find_by_id(id)
        .one(&transaction)
        .await.map_err(db_err)?
    {
        let event = model.into_active_model();
        event.delete(&transaction)
            .await.map_err(db_err)?;
    }
    transaction.commit()
        .await.map_err(db_err)?;

    Ok(StatusCode::NO_CONTENT)
}


async fn get_sheet(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) -> 
    Result<(StatusCode, Json<AttendanceSheetDetailModel>), (StatusCode, String)>
{
    let event = entities::attendance_sheets::Entity::find_by_id(id)
        .one(&state)
        .await.map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Class not found!".into()))?;

    Ok((StatusCode::OK, Json(event.into())))
}


async fn create_sheet(State(state): State<DatabaseConnection>,
                    OriginalUri(uri): OriginalUri,
                    Json(payload): Json<CreateAttendanceSheetModel>) ->
    Result<(StatusCode, Json<PostResponse>), (StatusCode, String)>
{

    let result = entities::attendance_sheets::ActiveModel 
    {
        name: Set(payload.name),
        event_id: Set(payload.event_id),
        session_duration: Set(payload.session_duration),
        no_timeout_flag: Set(payload.no_timeout_flag),
        ..Default::default()
    }.insert(&state)
    .await.map_err(db_err)?;

    Ok((StatusCode::CREATED, Json(PostResponse { location: format!("{}/{}", uri, result.id) })))
}

async fn update_sheet(State(state): State<DatabaseConnection>,
                    Path(id): Path<Uuid>,
                    Json(payload): Json<UpdateAttendanceSheetModel>) ->
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin()
        .await.map_err(db_err)?;

    let result = payload.to_active_model(id).update(&transaction).await;

    match result {
        Ok(_) => {
            transaction.commit().await.map_err(db_err)?;
            Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => {
            Err((StatusCode::NOT_FOUND, format!("id:{} Not Found!", id)))
        }
        Err(error) => Err(db_err(error))
    } 
}