use actix_web::{web, HttpResponse};
use validator::Validate;

use crate::db;
use crate::error::ApiError;
use crate::models::{CreateUserRequest, UpdateUserRequest};
use sqlx::MySqlPool;

pub async fn list_users(pool: web::Data<MySqlPool>) -> Result<HttpResponse, ApiError> {
    let users = db::get_all_users(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(users))
}

pub async fn get_user(pool: web::Data<MySqlPool>, id: web::Path<i32>) -> Result<HttpResponse, ApiError> {
    let user = db::get_user_by_id(pool.get_ref(), id.into_inner()).await?;
    match user {
        Some(u) => Ok(HttpResponse::Ok().json(u)),
        None => Err(ApiError::NotFound),
    }
}

pub async fn add_user(
    pool: web::Data<MySqlPool>,
    req: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, ApiError> {
    // Валидация
    req.validate()?;

    let user = db::create_user(pool.get_ref(), &req.name, &req.email).await?;
    Ok(HttpResponse::Created().json(user))
}

pub async fn edit_user(
    pool: web::Data<MySqlPool>,
    id: web::Path<i32>,
    req: web::Json<UpdateUserRequest>,
) -> Result<HttpResponse, ApiError> {
    // Валидация (проверит email, если он есть, и name, если он есть)
    req.validate()?;

    let user = db::update_user(pool.get_ref(), id.into_inner(), req.name.clone(), req.email.clone()).await?;
    match user {
        Some(u) => Ok(HttpResponse::Ok().json(u)),
        None => Err(ApiError::NotFound),
    }
}

pub async fn remove_user(pool: web::Data<MySqlPool>, id: web::Path<i32>) -> Result<HttpResponse, ApiError> {
    let deleted = db::delete_user(pool.get_ref(), id.into_inner()).await?;
    if deleted {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(ApiError::NotFound)
    }
}