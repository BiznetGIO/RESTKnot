//! Zone queries. They take a connection rather than the pool so a write and
//! its checks can share one transaction.

use sqlx::PgConnection;

use crate::errors::app::Error::{ZoneIdNotFound, ZoneNotFound};
use crate::models::domain as model;

/// A zone joined with its owner, followed by `$tail`.
macro_rules! select_zone {
    ($tail:literal) => {
        concat!(
            r#"SELECT z.id, COALESCE(z.zone, '') AS zone, z.user_id, u.email
            FROM "zone" z
            JOIN "user" u ON u.id = z.user_id "#,
            $tail
        )
    };
}

pub async fn all(conn: &mut PgConnection) -> Result<Vec<model::Zone>, crate::Error> {
    let zones = sqlx::query_as::<_, model::Zone>(select_zone!("ORDER BY z.id"))
        .fetch_all(&mut *conn)
        .await?;
    Ok(zones)
}

pub async fn by_user(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<model::Zone>, crate::Error> {
    let zones =
        sqlx::query_as::<_, model::Zone>(select_zone!("WHERE z.user_id = $1 ORDER BY z.id"))
            .bind(user_id)
            .fetch_all(&mut *conn)
            .await?;
    Ok(zones)
}

pub async fn one(conn: &mut PgConnection, id: i64) -> Result<model::Zone, crate::Error> {
    let zone = sqlx::query_as::<_, model::Zone>(select_zone!("WHERE z.id = $1"))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ZoneIdNotFound(id))?;
    Ok(zone)
}

pub async fn by_name(conn: &mut PgConnection, zone: &str) -> Result<model::Zone, crate::Error> {
    let found = sqlx::query_as::<_, model::Zone>(select_zone!("WHERE z.zone = $1 LIMIT 1"))
        .bind(zone)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ZoneNotFound(zone.to_string()))?;
    Ok(found)
}

pub async fn exists(conn: &mut PgConnection, zone: &str) -> Result<bool, crate::Error> {
    let found: Option<i64> = sqlx::query_scalar(r#"SELECT 1 FROM "zone" WHERE zone = $1 LIMIT 1"#)
        .bind(zone)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(found.is_some())
}

pub async fn create(
    conn: &mut PgConnection,
    zone: &str,
    user_id: i64,
) -> Result<i64, crate::Error> {
    let id: i64 =
        sqlx::query_scalar(r#"INSERT INTO "zone" (zone, user_id) VALUES ($1, $2) RETURNING id"#)
            .bind(zone)
            .bind(user_id)
            .fetch_one(&mut *conn)
            .await?;
    Ok(id)
}

/// Its records and their RDATA go with it (`ON DELETE CASCADE`).
pub async fn delete(conn: &mut PgConnection, id: i64) -> Result<(), crate::Error> {
    let result = sqlx::query(r#"DELETE FROM "zone" WHERE id = $1"#)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ZoneIdNotFound(id).into());
    }
    Ok(())
}
