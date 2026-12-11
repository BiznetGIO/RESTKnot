use crate::db::Db;
use crate::errors::app::Error::{UserEmailNotFound, UserNotFound};
use crate::models::user as model;

pub async fn all(db: &Db) -> Result<Vec<model::User>, crate::Error> {
    let users =
        sqlx::query_as::<_, model::User>(r#"SELECT id, email, created_at FROM "user" ORDER BY id"#)
            .fetch_all(db)
            .await?;
    Ok(users)
}

pub async fn one(db: &Db, id: i64) -> Result<model::User, crate::Error> {
    let user = sqlx::query_as::<_, model::User>(
        r#"SELECT id, email, created_at FROM "user" WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(UserNotFound(id))?;
    Ok(user)
}

pub async fn by_email(db: &Db, email: &str) -> Result<model::User, crate::Error> {
    find_by_email(db, email)
        .await?
        .ok_or_else(|| UserEmailNotFound(email.to_string()).into())
}

pub async fn find_by_email(db: &Db, email: &str) -> Result<Option<model::User>, crate::Error> {
    let user = sqlx::query_as::<_, model::User>(
        r#"SELECT id, email, created_at FROM "user" WHERE email = $1 LIMIT 1"#,
    )
    .bind(email)
    .fetch_optional(db)
    .await?;
    Ok(user)
}

pub async fn create(db: &Db, email: String) -> Result<model::User, crate::Error> {
    let user = sqlx::query_as::<_, model::User>(
        r#"INSERT INTO "user" (email) VALUES ($1) RETURNING id, email, created_at"#,
    )
    .bind(email)
    .fetch_one(db)
    .await?;
    Ok(user)
}

pub async fn update(db: &Db, id: i64, email: String) -> Result<model::User, crate::Error> {
    let user = sqlx::query_as::<_, model::User>(
        r#"UPDATE "user" SET email = $1 WHERE id = $2 RETURNING id, email, created_at"#,
    )
    .bind(email)
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(UserNotFound(id))?;
    Ok(user)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    let result = sqlx::query(r#"DELETE FROM "user" WHERE id = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(UserNotFound(id).into());
    }
    Ok(())
}
