//! Domains (zones). Adding one also adds its default SOA, NS, and CNAME
//! records. Every write runs in one transaction that is committed only after
//! the agents' Kafka messages are delivered.

use std::collections::HashMap;

use hickory_proto::rr::Name;
use sqlx::PgConnection;

use crate::db::Db;
use crate::errors::app::Error::{DuplicateZone, InvalidZone};
use crate::models::{domain as model, record::Record};
use crate::repos::{
    domain as repo, record as record_repo, rtype as rtype_repo, ttl as ttl_repo, user as user_repo,
};
use crate::router::AppState;
use crate::services::{command, rdata, serial};

/// The TTL of the default records, same as v0.7.
const DEFAULT_TTL: &str = "3600";

/// The default records of new zones, from the config.
#[derive(Clone)]
pub struct Defaults {
    /// `<mname> <rname>`.
    names: String,
    /// `<refresh> <retry> <expire> <minimum>`.
    timers: String,
    ns: Vec<String>,
}

impl Defaults {
    /// Parse and validate them, so a bad config fails at startup rather than
    /// on the first domain added.
    pub fn new(soa_rdata: &str, ns: &str) -> Result<Self, crate::Error> {
        let fields: Vec<&str> = soa_rdata.split_whitespace().collect();
        let [mname, rname, timers @ ..] = &fields[..] else {
            return Err(bad_default("DEFAULT_SOA_RDATA"));
        };
        let defaults = Self {
            names: format!("{mname} {rname}"),
            timers: timers.join(" "),
            ns: ns.split_whitespace().map(str::to_string).collect(),
        };
        if timers.len() != 4 || rdata::validate("SOA", &defaults.soa("2026010101")).is_err() {
            return Err(bad_default("DEFAULT_SOA_RDATA"));
        }
        if defaults.ns.is_empty()
            || defaults
                .ns
                .iter()
                .any(|ns| rdata::validate("NS", ns).is_err())
        {
            return Err(bad_default("DEFAULT_NS"));
        }
        Ok(defaults)
    }

    fn soa(&self, serial: &str) -> String {
        format!("{} {serial} {}", self.names, self.timers)
    }
}

fn bad_default(name: &str) -> crate::Error {
    crate::Error::InvalidArgument(format!("Bad `{name}`"))
}

pub async fn all(db: &Db) -> Result<Vec<model::Domain>, crate::Error> {
    let mut conn = db.acquire().await?;
    let zones = repo::all(&mut conn).await?;
    with_records(&mut conn, zones).await
}

pub async fn by_user(db: &Db, user_id: i64) -> Result<Vec<model::Domain>, crate::Error> {
    let mut conn = db.acquire().await?;
    let zones = repo::by_user(&mut conn, user_id).await?;
    with_records(&mut conn, zones).await
}

pub async fn find(db: &Db, query: &model::DomainQuery) -> Result<model::Domain, crate::Error> {
    let mut conn = db.acquire().await?;
    let zone = match (&query.name, query.id) {
        (Some(name), _) => repo::by_name(&mut conn, name.trim()).await?,
        (None, Some(id)) => repo::one(&mut conn, id).await?,
        (None, None) => {
            return Err(crate::Error::InvalidArgument(
                "either `id` or `name` is required".into(),
            ));
        }
    };
    let mut domains = with_records(&mut conn, vec![zone]).await?;
    Ok(domains.remove(0))
}

/// Add the zone to the Knot config, set its default records, then delegate it
/// to the master and the slaves.
pub async fn create(
    state: &AppState,
    input: &model::DomainInput,
) -> Result<model::DomainCreated, crate::Error> {
    let zone = input.zone.trim().to_string();
    validate_zone(&zone)?;
    user_repo::one(&state.db, input.user_id).await?;
    let ttl_id = ttl_repo::id_by_value(&state.db, DEFAULT_TTL).await?;
    let soa_id = rtype_repo::id_by_name(&state.db, "SOA").await?;
    let ns_id = rtype_repo::id_by_name(&state.db, "NS").await?;
    let cname_id = rtype_repo::id_by_name(&state.db, "CNAME").await?;

    let defaults = &state.defaults;
    let soa = defaults.soa(&format!("{}01", serial::today(state.utc_offset)));
    let cname = format!("{zone}.");
    let mut records = vec![(soa_id, "@", soa.as_str())];
    records.extend(defaults.ns.iter().map(|ns| (ns_id, "@", ns.as_str())));
    records.push((cname_id, "www", cname.as_str()));

    let mut tx = state.db.begin().await?;
    if repo::exists(&mut tx, &zone).await? {
        return Err(DuplicateZone(zone).into());
    }
    let zone_id = repo::create(&mut tx, &zone, input.user_id).await?;
    for (type_id, owner, rdata) in records {
        let fields = record_repo::Fields {
            zone_id,
            type_id,
            ttl_id,
            owner,
            rdata,
        };
        record_repo::create(&mut tx, &fields).await?;
    }
    let records = records_of(&mut tx, zone_id).await?;

    let servers = &state.cluster.knot_servers;
    let changes: Vec<_> = records.iter().map(|r| (command::ZONE_SET, r)).collect();
    let messages = [
        command::config(&zone, command::CONF_SET),
        command::zone(&zone, &changes),
        command::delegate(&zone, command::CONF_SET, command::Agent::Master, servers),
        command::delegate(&zone, command::CONF_SET, command::Agent::Slave, servers),
    ];
    for message in &messages {
        state.producer.send(&zone, message).await?;
    }
    // Commit only after Kafka took the messages: a failed send drops `tx`,
    // rolling back every write above. Hence the repos take `&mut tx`, not the pool.
    tx.commit().await?;
    Ok(model::DomainCreated { id: zone_id, zone })
}

/// Unset all the zone's records, then remove it from the Knot config.
pub async fn delete(
    state: &AppState,
    input: &model::DomainDeleteInput,
) -> Result<(), crate::Error> {
    let zone = input.zone.trim();
    let mut tx = state.db.begin().await?;
    let found = repo::by_name(&mut tx, zone).await?;
    let records = records_of(&mut tx, found.id).await?;
    repo::delete(&mut tx, found.id).await?;

    // Records must be unset one by one (`zone-purge` doesn't work), otherwise
    // they come back when a zone with the same name is added again.
    if !records.is_empty() {
        let changes: Vec<_> = records.iter().map(|r| (command::ZONE_UNSET, r)).collect();
        state
            .producer
            .send(zone, &command::zone(zone, &changes))
            .await?;
    }
    let message = command::config(zone, command::CONF_UNSET);
    state.producer.send(zone, &message).await?;
    // Commit only after Kafka took the messages: a failed send drops `tx`,
    // rolling back every write above. Hence the repos take `&mut tx`, not the pool.
    tx.commit().await?;
    Ok(())
}

/// Attach their records to the zones, keeping the zones' order.
async fn with_records(
    conn: &mut PgConnection,
    zones: Vec<model::Zone>,
) -> Result<Vec<model::Domain>, crate::Error> {
    let ids: Vec<i64> = zones.iter().map(|z| z.id).collect();
    let mut records: HashMap<i64, Vec<model::DomainRecord>> = HashMap::new();
    for row in record_repo::by_zones(conn, &ids).await? {
        records
            .entry(row.zone_id)
            .or_default()
            .push(row.record.into());
    }
    let domains = zones
        .into_iter()
        .map(|zone| model::Domain {
            zone_id: zone.id,
            records: records.remove(&zone.id).unwrap_or_default(),
            zone: zone.zone,
            user: model::DomainUser {
                id: zone.user_id,
                email: zone.email,
            },
        })
        .collect();
    Ok(domains)
}

async fn records_of(conn: &mut PgConnection, zone_id: i64) -> Result<Vec<Record>, crate::Error> {
    let rows = record_repo::by_zones(conn, &[zone_id]).await?;
    Ok(rows.into_iter().map(|row| row.record).collect())
}

/// A registrable hostname such as `example.com` or `sub.example.co.id`.
/// hickory checks the DNS syntax and length limits; on top of that a zone
/// needs at least two labels, a letters-only or punycode TLD, labels of
/// letters, digits, and inner hyphens, no trailing `.`, and no `www.` prefix.
fn validate_zone(zone: &str) -> Result<(), crate::Error> {
    let bad = |reason: &str| InvalidZone(zone.to_string(), reason.to_string());
    if zone.ends_with('.') {
        return Err(bad("must not end with `.`").into());
    }
    if zone.starts_with("www.") {
        return Err(bad("must not start with `www.`").into());
    }
    let name = Name::from_ascii(zone).map_err(|e| bad(&e.to_string()))?;
    let labels: Vec<&[u8]> = name.iter().collect();
    let [.., tld] = &labels[..] else {
        return Err(bad("can't be empty").into());
    };
    if labels.len() < 2 {
        return Err(bad("needs at least two labels, e.g. `example.com`").into());
    }
    let is_tld = tld.len() >= 2 && tld.iter().all(u8::is_ascii_alphabetic);
    if !is_tld && !tld.to_ascii_lowercase().starts_with(b"xn--") {
        return Err(bad("TLD must be letters only, or punycode (`xn--`)").into());
    }
    let is_hostname_label = |label: &&[u8]| {
        label
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || c == b'-')
            && label.first() != Some(&b'-')
            && label.last() != Some(&b'-')
    };
    if !labels.iter().all(is_hostname_label) {
        return Err(bad("labels are letters, digits, and inner hyphens only").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_zone() {
        for ok in [
            "example.com",
            "my-site.id",
            "sub.example.com",
            "example.co.id",
            "a.b.co.id",
            "EXAMPLE.com",
            // Looser than v0.7: any depth, punycode TLDs.
            "a.b.c.example.com",
            "example.xn--p1ai",
        ] {
            assert!(super::validate_zone(ok).is_ok(), "{ok}");
        }
        for bad in [
            "",
            "com",
            "example.c",
            "-example.com",
            "example-.com",
            "example.c-m",
            "www.example.com",
            "https://example.com",
            "example.com.",
            "exa_mple.com",
            "exa mple.com",
            // Stricter than v0.7: numeric TLDs.
            "example.123",
            "a..com",
        ] {
            assert!(super::validate_zone(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn defaults_new() {
        let defaults = Defaults::new(
            "one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400",
            "one.dns.id. two.dns.id.",
        )
        .unwrap();
        assert_eq!(
            defaults.soa("2026112601"),
            "one.dns.id. hostmaster.dns.id. 2026112601 3600 1800 604800 86400"
        );
        assert_eq!(defaults.ns, ["one.dns.id.", "two.dns.id."]);
        assert!(Defaults::new("one.dns.id. hostmaster.dns.id. 3600", "one.dns.id.").is_err());
        assert!(
            Defaults::new("one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400", "").is_err()
        );
    }
}
