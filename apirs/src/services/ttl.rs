use crate::db::Db;
use crate::models::ttl as model;
use crate::repos::ttl as repo;

pub async fn all(db: &Db) -> Result<Vec<model::Ttl>, crate::Error> {
    let ttls = repo::all(db).await?;
    Ok(ttls)
}

pub async fn one(db: &Db, id: i64) -> Result<model::Ttl, crate::Error> {
    let ttl = repo::one(db, id).await?;
    Ok(ttl)
}

pub async fn create(db: &Db, input: &model::TtlInput) -> Result<model::Ttl, crate::Error> {
    let ttl = validate(input)?;
    let ttl = repo::create(db, ttl).await?;
    Ok(ttl)
}

pub async fn update(db: &Db, id: i64, input: &model::TtlInput) -> Result<model::Ttl, crate::Error> {
    let ttl = validate(input)?;
    let ttl = repo::update(db, id, ttl).await?;
    Ok(ttl)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    repo::delete(db, id).await?;
    Ok(())
}

/// A TTL must be a whole number of seconds.
fn validate(input: &model::TtlInput) -> Result<String, crate::Error> {
    let ttl = input.ttl.trim();
    ttl.parse::<u32>().map_err(|_| {
        crate::Error::InvalidArgument(format!("`ttl` must be a non-negative integer, got `{ttl}`"))
    })?;
    Ok(ttl.to_string())
}
