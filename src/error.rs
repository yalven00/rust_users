use actix_web::{HttpResponse, ResponseError};
use sqlx::Error as SqlxError;
use std::fmt;
use validator::ValidationErrors;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Database error: {0}")]
    Database(#[from] SqlxError),
    #[error("Validation error: {0}")]
    Validation(#[from] ValidationErrors),
    #[error("User not found")]
    NotFound,
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::Database(_) => HttpResponse::InternalServerError().json("Internal server error"),
            ApiError::Validation(errs) => HttpResponse::BadRequest().json(errs),
            ApiError::NotFound => HttpResponse::NotFound().json("User not found"),
        }
    }
}