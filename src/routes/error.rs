use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::{DbErr, sea_query::value::prelude::serde_json::json};

pub enum ErrorResponse {
    NotFound(String),
    BadReq(String),
    Unauthorized,
    Forbidden,
    InternalError,
}

impl From<DbErr> for ErrorResponse {
    fn from(value: DbErr) -> Self {
        match value {
            DbErr::RecordNotFound(message) => ErrorResponse::NotFound(message),
            err => {
                eprint!("Database Error: {:?}", err);
                ErrorResponse::InternalError
            }
        }
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        let (status_code, response_msg) = match self {
            ErrorResponse::NotFound(error_msg) => (StatusCode::NOT_FOUND, error_msg),
            ErrorResponse::BadReq(error_msg) => (StatusCode::BAD_REQUEST, error_msg),
            ErrorResponse::Unauthorized => (StatusCode::UNAUTHORIZED, "".into()),
            ErrorResponse::Forbidden => (StatusCode::FORBIDDEN, "".into()),
            ErrorResponse::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, "".into()),
        };

        (status_code, Json(json!({"message": response_msg}))).into_response()
    }
}
