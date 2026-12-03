use crate::db::Db;
use crate::errors::app::Error::{TypeNameNotFound, TypeNotFound};
use crate::models::rtype as model;

pub async fn all(db: &Db) -> Result<Vec<model::RecordType>, crate::Error> {
    let types =
        sqlx::query_as::<_, model::RecordType>(r#"SELECT id, "type" FROM "type" ORDER BY id"#)
            .fetch_all(db)
            .await?;
    Ok(types)
}

pub async fn one(db: &Db, id: i64) -> Result<model::RecordType, crate::Error> {
    let record_type =
        sqlx::query_as::<_, model::RecordType>(r#"SELECT id, "type" FROM "type" WHERE id = $1"#)
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or(TypeNotFound(id))?;
    Ok(record_type)
}

pub async fn create(db: &Db, record_type: String) -> Result<model::RecordType, crate::Error> {
    let record_type = sqlx::query_as::<_, model::RecordType>(
        r#"INSERT INTO "type" ("type") VALUES ($1) RETURNING id, "type""#,
    )
    .bind(record_type)
    .fetch_one(db)
    .await?;
    Ok(record_type)
}

pub async fn update(
    db: &Db,
    id: i64,
    record_type: String,
) -> Result<model::RecordType, crate::Error> {
    let record_type = sqlx::query_as::<_, model::RecordType>(
        r#"UPDATE "type" SET "type" = $1 WHERE id = $2 RETURNING id, "type""#,
    )
    .bind(record_type)
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(TypeNotFound(id))?;
    Ok(record_type)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    let result = sqlx::query(r#"DELETE FROM "type" WHERE id = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(TypeNotFound(id).into());
    }
    Ok(())
}

/// The id of the record type named `name`, e.g. `"CNAME"`.
pub async fn id_by_name(db: &Db, name: &str) -> Result<i64, crate::Error> {
    let id: Option<i64> = sqlx::query_scalar(r#"SELECT id FROM "type" WHERE "type" = $1 LIMIT 1"#)
        .bind(name)
        .fetch_optional(db)
        .await?;
    Ok(id.ok_or_else(|| TypeNameNotFound(name.to_string()))?)
}
