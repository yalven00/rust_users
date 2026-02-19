use sqlx::mysql::MySqlPool;
use crate::models::User;

pub async fn get_all_users(pool: &MySqlPool) -> Result<Vec<User>, sqlx::Error> {
    let users = sqlx::query_as!(User, "SELECT id, name, email FROM users")
        .fetch_all(pool)
        .await?;
    Ok(users)
}

pub async fn get_user_by_id(pool: &MySqlPool, id: i32) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as!(User, "SELECT id, name, email FROM users WHERE id = ?", id)
        .fetch_optional(pool)
        .await?;
    Ok(user)
}

pub async fn create_user(pool: &MySqlPool, name: &str, email: &str) -> Result<User, sqlx::Error> {
    let id = sqlx::query!("INSERT INTO users (name, email) VALUES (?, ?)", name, email)
        .execute(pool)
        .await?
        .last_insert_id();

    let user = sqlx::query_as!(User, "SELECT id, name, email FROM users WHERE id = ?", id)
        .fetch_one(pool)
        .await?;
    Ok(user)
}

pub async fn update_user(
    pool: &MySqlPool,
    id: i32,
    name: Option<String>,
    email: Option<String>,
) -> Result<Option<User>, sqlx::Error> {
    let current = get_user_by_id(pool, id).await?;
    if current.is_none() {
        return Ok(None);
    }
    let current = current.unwrap();

    let new_name = name.unwrap_or(current.name);
    let new_email = email.unwrap_or(current.email);

    sqlx::query!(
        "UPDATE users SET name = ?, email = ? WHERE id = ?",
        new_name,
        new_email,
        id
    )
    .execute(pool)
    .await?;

    get_user_by_id(pool, id).await
}

pub async fn delete_user(pool: &MySqlPool, id: i32) -> Result<bool, sqlx::Error> {
    let rows_affected = sqlx::query!("DELETE FROM users WHERE id = ?", id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(rows_affected > 0)
}