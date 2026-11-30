use axum::{
    Json, Router, extract::{OriginalUri, Path, State}, http::StatusCode, routing::{get, post, put}, middleware
};
use bcrypt::{DEFAULT_COST, hash};
use sea_orm::{EntityLoaderTrait, IntoActiveModel, Set, TransactionTrait, entity::prelude::*};
use tokio::task::JoinSet;
use crate::dto::{self, CreateStudentModel, PostResponse, StudentDetailsModel, UpdateStudentModel};
use crate::entities;
use crate::routes::error::db_err;
use super::auth::*;

pub fn student_routes() -> Router<DatabaseConnection>
{
    let admin_only = Router::new()
        .route("/", get(list_students).post(create_student))
        .route("/batch", post(batch_creation))
        .route("/{id}", put(update_student).delete(delete_student))
        .route_layer(middleware::from_fn(require_admin));

    let normal_routes = Router::new()
        .route("/{id}", get(get_student))
        .route_layer(middleware::from_fn(require_admin_or_self));

    Router::new()
        .merge(admin_only)
        .merge(normal_routes)
}


async fn batch_creation( State(state): State<DatabaseConnection>, Json(payload): Json<Vec<CreateStudentModel>>,) -> 
    Result<StatusCode, (StatusCode, String)> 
{
    if payload.is_empty() 
    {
        return Ok(StatusCode::CREATED);
    }
    let mut set = JoinSet::new();

    for item in payload {
        set.spawn_blocking(move || {
            let hashed_password = hash(item.password, DEFAULT_COST)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            Ok::<_, (StatusCode, String)>(entities::students::ActiveModel {
                id: Set(item.student_info.id),
                name: Set(item.student_info.name),
                class_id: Set(item.class_id),
                password_hash: Set(hashed_password),
                ..Default::default()
            })
        });
    }

    let mut students = Vec::with_capacity(set.len());
    while let Some(res) = set.join_next().await {
        let active_model = res
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;
        students.push(active_model);
    }

    entities::students::Entity::insert_many(students)
        .exec(&state)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::CREATED)
}


async fn delete_student(State(state): State<DatabaseConnection>, Path(id): Path<String>) -> 
    Result<StatusCode, (StatusCode, String)>
{
    let transaction = state.begin()
        .await
        .map_err(db_err)?;

    if let Some(model) = entities::students::Entity::find_by_id(id)
        .one(&transaction)
        .await.map_err(db_err)?
    {
        let student = model.into_active_model();
        student.delete(&transaction)
            .await.map_err(db_err)?;
    }
    transaction.commit()
        .await.map_err(db_err)?;

    Ok(StatusCode::NO_CONTENT)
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
    let hashed_password = match payload.password_hash.as_ref() {
        Some(password) => {
            let password = password.to_owned();

            let hashed = tokio::task::spawn_blocking(move || {
                hash(password, DEFAULT_COST)
            })
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            Some(hashed)
        }
        None => None,
    };



    let result = payload.to_active_model(id.clone(), hashed_password).update(&transaction).await;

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

async fn get_student(State(state): State<DatabaseConnection>, Path(id): Path<String>) ->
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