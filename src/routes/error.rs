use axum::http::StatusCode;
use sea_orm::DbErr;

pub fn db_err(_: DbErr) -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Database Shat Itself".into(),
    )
}
