use crate::db::Db;
use crate::errors::app::Error::{TtlNotFound, TtlValueNotFound};
use crate::models::ttl as model;

pub async fn all(db: &Db) -> Result<Vec<model::Ttl>, crate::Error> {
    let ttls = sqlx::query_as::<_, model::Ttl>(r#"SELECT id, ttl FROM "ttl" ORDER BY id"#)
        .fetch_all(db)
        .await?;
    Ok(ttls)
}

pub async fn one(db: &Db, id: i64) -> Result<model::Ttl, crate::Error> {
    let ttl = sqlx::query_as::<_, model::Ttl>(r#"SELECT id, ttl FROM "ttl" WHERE id = $1"#)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(TtlNotFound(id))?;
    Ok(ttl)
}

pub async fn create(db: &Db, ttl: String) -> Result<model::Ttl, crate::Error> {
    let ttl =
        sqlx::query_as::<_, model::Ttl>(r#"INSERT INTO "ttl" (ttl) VALUES ($1) RETURNING id, ttl"#)
            .bind(ttl)
            .fetch_one(db)
            .await?;
    Ok(ttl)
}

pub async fn update(db: &Db, id: i64, ttl: String) -> Result<model::Ttl, crate::Error> {
    let ttl = sqlx::query_as::<_, model::Ttl>(
        r#"UPDATE "ttl" SET ttl = $1 WHERE id = $2 RETURNING id, ttl"#,
    )
    .bind(ttl)
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(TtlNotFound(id))?;
    Ok(ttl)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    let result = sqlx::query(r#"DELETE FROM "ttl" WHERE id = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(TtlNotFound(id).into());
    }
    Ok(())
}

/// The id of the TTL whose value is `ttl`, e.g. `"3600"`.
pub async fn id_by_value(db: &Db, ttl: &str) -> Result<i64, crate::Error> {
    let id: Option<i64> = sqlx::query_scalar(r#"SELECT id FROM "ttl" WHERE ttl = $1 LIMIT 1"#)
        .bind(ttl)
        .fetch_optional(db)
        .await?;
    Ok(id.ok_or_else(|| TtlValueNotFound(ttl.to_string()))?)
}
