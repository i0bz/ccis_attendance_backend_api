use axum::{
    Json, Router, extract::{OriginalUri, Path, State}, http::StatusCode, routing::{get, post},
};
use bcrypt::{DEFAULT_COST, hash};
use sea_orm::{EntityLoaderTrait, Set, TransactionTrait, entity::prelude::*};
use crate::dto::{self, CreateStudentModel, PostResponse, StudentDetailsModel, UpdateStudentModel};
use crate::entities;
use crate::routes::error::db_err;

pub fn student_routes() -> Router<DatabaseConnection>
{
    Router::new()
    .route("/", get(list_students).post(create_student))
    .route("/{id}", get(get_student).put(update_student))
}


async fn create_student(State(state): State<DatabaseConnection>, 
                        OriginalUri(uri): OriginalUri,
                        Json(payload): Json<CreateStudentModel>) ->
    Result<(StatusCode, Json<dto::PostResponse>), (StatusCode, String)>
{
    let hashed_password = tokio::task::spawn_blocking(move || hash(payload.password, DEFAULT_COST))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let model = entities::students::ActiveModel {
        id: Set(payload.student_info.id),
        name: Set(payload.student_info.name),
        password_hash: Set(hashed_password),
        class_id: Set(payload.class_id),
    }.insert(&state).await.map_err(db_err)?;

    Ok((StatusCode::OK, Json(PostResponse { location: format!("{}/{}", uri, model.id)})))
}


async fn update_student(State(state): State<DatabaseConnection>,
                    Path(id): Path<String>,
                    Json(payload): Json<UpdateStudentModel>) ->
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin().await.map_err(db_err)?;

    let result = payload.to_active_model(id.clone()).update(&transaction).await;

    match result {
        Ok(_) => {
            transaction.commit().await.map_err(db_err)?;
            return Ok(StatusCode::OK)
        }
        Err(DbErr::RecordNotUpdated) => {
            return Err((StatusCode::NOT_FOUND, format!("id:{} Not Found!", id)))
        }
        Err(error) => return Err(db_err(error))
    } 
}



async fn list_students(State(state): State<DatabaseConnection>) ->
    Result<(StatusCode, Json<Vec<dto::StudentSummaryModel>>), (StatusCode, String)>
{
    let students = entities::students::Entity::find()
        .all(&state)
        .await
        .map_err(db_err)?;

    let dtos: Vec<dto::StudentSummaryModel> = students
        .into_iter()
        .map(Into::into)
        .collect();

    Ok((StatusCode::OK, Json(dtos)))
}

async fn get_student(State(state): State<DatabaseConnection>, Path(id): Path<Uuid>) ->
    Result<(StatusCode, Json<StudentDetailsModel>), (StatusCode, String)>
{
    let student = entities::students::Entity::load()
        .with(entities::class_groups::Entity)
        .with((entities::org_positions::Entity, entities::organizations::Entity))
        .filter_by_id(id)
        .one(&state)
        .await
        .map_err(db_err)?
        .ok_or((StatusCode::NOT_FOUND, "Student not found!".to_string()))?;

    Ok((StatusCode::OK, Json(student.into())))
}