//! Record queries. They take a connection rather than the pool so a write and
//! its checks can share one transaction.

use sqlx::PgConnection;

use crate::errors::app::Error::{RecordNotFound, ZoneNotFound};
use crate::models::record as model;

/// A record joined with its zone, type, TTL, and RDATA, followed by `$tail`.
/// A macro rather than `format!` so the SQL stays a `&'static str`.
macro_rules! select_record {
    ($tail:literal) => {
        concat!(
            r#"SELECT r.id, r.owner, d.rdata, z.zone, t."type", l.ttl
            FROM "record" r
            JOIN "zone" z ON z.id = r.zone_id
            JOIN "type" t ON t.id = r.type_id
            JOIN "ttl" l ON l.id = r.ttl_id
            LEFT JOIN "rdata" d ON d.record_id = r.id "#,
            $tail
        )
    };
}

pub async fn all(conn: &mut PgConnection) -> Result<Vec<model::Record>, crate::Error> {
    let records = sqlx::query_as::<_, model::Record>(select_record!("ORDER BY r.id"))
        .fetch_all(&mut *conn)
        .await?;
    Ok(records)
}

pub async fn one(conn: &mut PgConnection, id: i64) -> Result<model::Record, crate::Error> {
    let record = sqlx::query_as::<_, model::Record>(select_record!("WHERE r.id = $1"))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(RecordNotFound(id))?;
    Ok(record)
}

/// A record with the id of its zone.
#[derive(sqlx::FromRow)]
pub struct ZoneRecord {
    pub zone_id: i64,
    #[sqlx(flatten)]
    pub record: model::Record,
}

/// The records of the given zones.
pub async fn by_zones(
    conn: &mut PgConnection,
    zone_ids: &[i64],
) -> Result<Vec<ZoneRecord>, crate::Error> {
    let records = sqlx::query_as::<_, ZoneRecord>(concat!(
        r#"SELECT r.zone_id, r.id, r.owner, d.rdata, z.zone, t."type", l.ttl
        FROM "record" r
        JOIN "zone" z ON z.id = r.zone_id
        JOIN "type" t ON t.id = r.type_id
        JOIN "ttl" l ON l.id = r.ttl_id
        LEFT JOIN "rdata" d ON d.record_id = r.id "#,
        "WHERE r.zone_id = ANY($1) ORDER BY r.id"
    ))
    .bind(zone_ids)
    .fetch_all(&mut *conn)
    .await?;
    Ok(records)
}

pub async fn zone_id(conn: &mut PgConnection, zone: &str) -> Result<i64, crate::Error> {
    let id: Option<i64> = sqlx::query_scalar(r#"SELECT id FROM "zone" WHERE zone = $1 LIMIT 1"#)
        .bind(zone)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(id.ok_or_else(|| ZoneNotFound(zone.to_string()))?)
}

/// The columns that make up a record.
pub struct Fields<'a> {
    pub zone_id: i64,
    pub type_id: i64,
    pub ttl_id: i64,
    pub owner: &'a str,
    pub rdata: &'a str,
}

/// Whether a record with exactly these fields exists, other than `except`.
pub async fn exists(
    conn: &mut PgConnection,
    fields: &Fields<'_>,
    except: Option<i64>,
) -> Result<bool, crate::Error> {
    let found: Option<i64> = sqlx::query_scalar(
        r#"
        SELECT 1 FROM "record" r
        JOIN "rdata" d ON d.record_id = r.id
        WHERE r.zone_id = $1 AND r.type_id = $2 AND r.ttl_id = $3 AND r.owner = $4
          AND d.rdata = $5 AND ($6::INT8 IS NULL OR r.id <> $6)
        LIMIT 1
        "#,
    )
    .bind(fields.zone_id)
    .bind(fields.type_id)
    .bind(fields.ttl_id)
    .bind(fields.owner)
    .bind(fields.rdata)
    .bind(except)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(found.is_some())
}

/// Whether the zone has a record of type `rtype` owned by `owner`, other than `except`.
pub async fn owner_taken(
    conn: &mut PgConnection,
    zone_id: i64,
    rtype: &str,
    owner: &str,
    except: Option<i64>,
) -> Result<bool, crate::Error> {
    let found: Option<i64> = sqlx::query_scalar(
        r#"
        SELECT 1 FROM "record" r
        JOIN "type" t ON t.id = r.type_id
        WHERE r.zone_id = $1 AND t."type" = $2 AND r.owner = $3
          AND ($4::INT8 IS NULL OR r.id <> $4)
        LIMIT 1
        "#,
    )
    .bind(zone_id)
    .bind(rtype)
    .bind(owner)
    .bind(except)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(found.is_some())
}

/// The zone's SOA record: its id and RDATA.
pub async fn soa(
    conn: &mut PgConnection,
    zone_id: i64,
) -> Result<Option<(i64, String)>, crate::Error> {
    let soa: Option<(i64, Option<String>)> = sqlx::query_as(
        r#"
        SELECT r.id, d.rdata FROM "record" r
        JOIN "type" t ON t.id = r.type_id
        JOIN "rdata" d ON d.record_id = r.id
        WHERE r.zone_id = $1 AND t."type" = 'SOA'
        ORDER BY r.id
        LIMIT 1
        "#,
    )
    .bind(zone_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(soa.and_then(|(id, rdata)| Some((id, rdata?))))
}

pub async fn create(conn: &mut PgConnection, fields: &Fields<'_>) -> Result<i64, crate::Error> {
    let id: i64 = sqlx::query_scalar(
        r#"INSERT INTO "record" (owner, zone_id, type_id, ttl_id) VALUES ($1, $2, $3, $4) RETURNING id"#,
    )
    .bind(fields.owner)
    .bind(fields.zone_id)
    .bind(fields.type_id)
    .bind(fields.ttl_id)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query(r#"INSERT INTO "rdata" (rdata, record_id) VALUES ($1, $2)"#)
        .bind(fields.rdata)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(id)
}

pub async fn update(
    conn: &mut PgConnection,
    id: i64,
    fields: &Fields<'_>,
) -> Result<(), crate::Error> {
    let result = sqlx::query(
        r#"UPDATE "record" SET owner = $1, zone_id = $2, type_id = $3, ttl_id = $4 WHERE id = $5"#,
    )
    .bind(fields.owner)
    .bind(fields.zone_id)
    .bind(fields.type_id)
    .bind(fields.ttl_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    if result.rows_affected() == 0 {
        return Err(RecordNotFound(id).into());
    }
    set_rdata(conn, id, fields.rdata).await
}

pub async fn set_rdata(conn: &mut PgConnection, id: i64, rdata: &str) -> Result<(), crate::Error> {
    sqlx::query(r#"UPDATE "rdata" SET rdata = $1 WHERE record_id = $2"#)
        .bind(rdata)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Its RDATA goes with it (`ON DELETE CASCADE`).
pub async fn delete(conn: &mut PgConnection, id: i64) -> Result<(), crate::Error> {
    let result = sqlx::query(r#"DELETE FROM "record" WHERE id = $1"#)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    if result.rows_affected() == 0 {
        return Err(RecordNotFound(id).into());
    }
    Ok(())
}
