use crate::db::Db;
use crate::models::rtype as model;
use crate::repos::rtype as repo;

/// A record type must be a non-empty alphanumeric mnemonic, stored uppercased.
fn validate(input: &model::RecordTypeInput) -> Result<String, crate::Error> {
    let record_type = input.record_type.trim();
    if record_type.is_empty() || !record_type.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(crate::Error::InvalidArgument(format!(
            "`type` must be a non-empty alphanumeric string, got `{record_type}`"
        )));
    }
    Ok(record_type.to_ascii_uppercase())
}

pub async fn all(db: &Db) -> Result<Vec<model::RecordType>, crate::Error> {
    let types = repo::all(db).await?;
    Ok(types)
}

pub async fn one(db: &Db, id: i64) -> Result<model::RecordType, crate::Error> {
    let record_type = repo::one(db, id).await?;
    Ok(record_type)
}

pub async fn create(
    db: &Db,
    input: &model::RecordTypeInput,
) -> Result<model::RecordType, crate::Error> {
    let record_type = validate(input)?;
    let record_type = repo::create(db, record_type).await?;
    Ok(record_type)
}

pub async fn update(
    db: &Db,
    id: i64,
    input: &model::RecordTypeInput,
) -> Result<model::RecordType, crate::Error> {
    let record_type = validate(input)?;
    let record_type = repo::update(db, id, record_type).await?;
    Ok(record_type)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    repo::delete(db, id).await?;
    Ok(())
}
