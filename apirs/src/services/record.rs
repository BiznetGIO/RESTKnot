//! Records. Every write runs in one transaction that is committed only after
//! the agents' Kafka message is delivered, so a failed send leaves the
//! database untouched.

use sqlx::PgConnection;

use crate::db::Db;
use crate::errors::app::Error as AppError;
use crate::errors::app::Error::{
    AOwnerExists, CnameAtRoot, CnameOwnerExists, NoSoaRecord, RecordExists, SerialLimitReached,
    SoaUndeletable,
};
use crate::models::record as model;
use crate::repos::{record as repo, rtype as rtype_repo, ttl as ttl_repo};
use crate::router::AppState;
use crate::services::{command, rdata, serial};

/// The form, normalized and validated.
struct Input {
    zone: String,
    owner: String,
    rtype: String,
    rdata: String,
    ttl: String,
}

impl TryFrom<&model::RecordInput> for Input {
    type Error = crate::Error;

    fn try_from(input: &model::RecordInput) -> Result<Self, Self::Error> {
        let input = Self {
            zone: input.zone.trim().to_string(),
            owner: input.owner.trim().to_lowercase(),
            rtype: input.rtype.trim().to_uppercase(),
            rdata: input.rdata.clone(),
            ttl: input.ttl.trim().to_string(),
        };
        rdata::validate(&input.rtype, &input.rdata)?;
        rdata::validate_owner(&input.owner)?;
        Ok(input)
    }
}

pub async fn all(db: &Db) -> Result<Vec<model::Record>, crate::Error> {
    let mut conn = db.acquire().await?;
    repo::all(&mut conn).await
}

pub async fn one(db: &Db, id: i64) -> Result<model::Record, crate::Error> {
    let mut conn = db.acquire().await?;
    repo::one(&mut conn, id).await
}

/// Adding a record that breaks IETF best practice (RFC 1912) is allowed;
/// only the rules in [`check_rules`] are enforced, same as Knot.
pub async fn create(
    state: &AppState,
    input: &model::RecordInput,
) -> Result<model::Record, crate::Error> {
    let input = Input::try_from(input)?;
    let type_id = rtype_repo::id_by_name(&state.db, &input.rtype).await?;
    let ttl_id = ttl_repo::id_by_value(&state.db, &input.ttl).await?;

    let mut tx = state.db.begin().await?;
    let zone_id = repo::zone_id(&mut tx, &input.zone).await?;
    let fields = fields(&input, zone_id, type_id, ttl_id);
    check_rules(&mut tx, &input, &fields, None).await?;
    let soa = load_soa(&mut tx, state, zone_id, &input.zone).await?;

    let id = repo::create(&mut tx, &fields).await?;
    if input.rtype != "SOA" {
        soa.bump(&mut tx, 1).await?;
    }
    let record = repo::one(&mut tx, id).await?;

    let message = command::zone(&input.zone, &[(command::ZONE_SET, &record)]);
    state.producer.send(&input.zone, &message).await?;
    // Commit only after Kafka took the messages: a failed send drops `tx`,
    // rolling back every write above. Hence the repos take `&mut tx`, not the pool.
    tx.commit().await?;
    Ok(record)
}

pub async fn update(
    state: &AppState,
    id: i64,
    input: &model::RecordInput,
) -> Result<model::Record, crate::Error> {
    let input = Input::try_from(input)?;
    let type_id = rtype_repo::id_by_name(&state.db, &input.rtype).await?;
    let ttl_id = ttl_repo::id_by_value(&state.db, &input.ttl).await?;

    let mut tx = state.db.begin().await?;
    let old = repo::one(&mut tx, id).await?;
    let zone_id = repo::zone_id(&mut tx, &input.zone).await?;
    let fields = fields(&input, zone_id, type_id, ttl_id);
    check_rules(&mut tx, &input, &fields, Some(id)).await?;
    let soa = load_soa(&mut tx, state, zone_id, &input.zone).await?;

    repo::update(&mut tx, id, &fields).await?;
    if input.rtype != "SOA" {
        // v0.7 bumps by 2 on edit: one for the unset, one for the set.
        soa.bump(&mut tx, 2).await?;
    }
    let new = repo::one(&mut tx, id).await?;

    let old_zone = old.zone.clone().unwrap_or_default();
    if old_zone == input.zone {
        // Same zone: swap it in a single Knot transaction.
        let changes = [(command::ZONE_UNSET, &old), (command::ZONE_SET, &new)];
        let message = command::zone(&input.zone, &changes);
        state.producer.send(&input.zone, &message).await?;
    } else {
        let unset = command::zone(&old_zone, &[(command::ZONE_UNSET, &old)]);
        state.producer.send(&old_zone, &unset).await?;
        let set = command::zone(&input.zone, &[(command::ZONE_SET, &new)]);
        state.producer.send(&input.zone, &set).await?;
    }
    // Commit only after Kafka took the messages: a failed send drops `tx`,
    // rolling back every write above. Hence the repos take `&mut tx`, not the pool.
    tx.commit().await?;
    Ok(new)
}

/// A zone must always have one SOA record, so it can be edited but not deleted.
pub async fn delete(state: &AppState, id: i64) -> Result<(), crate::Error> {
    let mut tx = state.db.begin().await?;
    let record = repo::one(&mut tx, id).await?;
    if record.record_type.as_deref() == Some("SOA") {
        return Err(SoaUndeletable.into());
    }
    let zone = record.zone.clone().unwrap_or_default();
    let zone_id = repo::zone_id(&mut tx, &zone).await?;
    let soa = load_soa(&mut tx, state, zone_id, &zone).await?;

    soa.bump(&mut tx, 1).await?;
    repo::delete(&mut tx, id).await?;

    let message = command::zone(&zone, &[(command::ZONE_UNSET, &record)]);
    state.producer.send(&zone, &message).await?;
    // Commit only after Kafka took the messages: a failed send drops `tx`,
    // rolling back every write above. Hence the repos take `&mut tx`, not the pool.
    tx.commit().await?;
    Ok(())
}

fn fields(input: &Input, zone_id: i64, type_id: i64, ttl_id: i64) -> repo::Fields<'_> {
    repo::Fields {
        zone_id,
        type_id,
        ttl_id,
        owner: &input.owner,
        rdata: &input.rdata,
    }
}

/// DNS rules, ported from v0.7 `rules.py`:
/// - no exact duplicate records
/// - a CNAME owner can't be shared with another CNAME or an A record, and can't be the zone root
/// - an A or AAAA owner can't be shared with a CNAME
///
/// `except` is the record being edited, so it doesn't conflict with itself.
async fn check_rules(
    conn: &mut PgConnection,
    input: &Input,
    fields: &repo::Fields<'_>,
    except: Option<i64>,
) -> Result<(), crate::Error> {
    if repo::exists(conn, fields, except).await? {
        return Err(RecordExists.into());
    }
    // Which existing record types, sharing the owner, block this one.
    let conflicts: &[(&str, AppError)] = match input.rtype.as_str() {
        "CNAME" => &[("CNAME", CnameOwnerExists), ("A", AOwnerExists)],
        "A" | "AAAA" => &[("CNAME", CnameOwnerExists)],
        _ => &[],
    };
    for (rtype, err) in conflicts {
        if repo::owner_taken(conn, fields.zone_id, rtype, &input.owner, except).await? {
            return Err(err.clone().into());
        }
    }
    if input.rtype == "CNAME" {
        let root = format!("{}.", input.zone.to_lowercase());
        if input.owner == "@" || input.owner == root {
            return Err(CnameAtRoot.into());
        }
    }
    Ok(())
}

/// The zone's SOA record, used to bump its serial after each change.
struct Soa {
    id: i64,
    rdata: String,
    today: String,
}

impl Soa {
    async fn bump(&self, conn: &mut PgConnection, by: u32) -> Result<(), crate::Error> {
        let serial = serial::increment(serial::of(&self.rdata), &self.today, by);
        repo::set_rdata(conn, self.id, &serial::replace(&self.rdata, &serial)).await
    }
}

/// Load the zone's SOA, failing if the zone can't take another change today.
async fn load_soa(
    conn: &mut PgConnection,
    state: &AppState,
    zone_id: i64,
    zone: &str,
) -> Result<Soa, crate::Error> {
    let (id, rdata) = repo::soa(conn, zone_id)
        .await?
        .ok_or_else(|| NoSoaRecord(zone.to_string()))?;
    let today = serial::today(state.utc_offset);
    if serial::is_exhausted(serial::of(&rdata), &today) {
        return Err(SerialLimitReached(zone.to_string()).into());
    }
    Ok(Soa { id, rdata, today })
}
