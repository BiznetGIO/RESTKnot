//! Knot commands sent to the agents through Kafka, same JSON as v0.7.

use serde_json::{Value, json};

use crate::models::{meta::KnotServers, record::Record};

pub const ZONE_SET: &str = "zone-set";
pub const ZONE_UNSET: &str = "zone-unset";
pub const CONF_SET: &str = "conf-set";
pub const CONF_UNSET: &str = "conf-unset";

/// One zone transaction applying `changes` (command, record) in order.
/// Zone data only goes to the master; slaves get it through AXFR.
pub fn zone(zone: &str, changes: &[(&str, &Record)]) -> Value {
    let mut knot = vec![json!({ "cmd": "zone-begin", "zone": zone })];
    knot.extend(changes.iter().map(|(cmd, record)| zone_entry(cmd, record)));
    knot.push(json!({ "cmd": "zone-commit", "zone": zone }));
    json!({ "agent": { "agent_type": ["master"] }, "knot": knot })
}

/// Add (`conf-set`) or remove (`conf-unset`) the zone from the Knot config,
/// on both the master and the slaves.
pub fn config(zone: &str, cmd: &str) -> Value {
    json!({
        "agent": { "agent_type": ["master", "slave"] },
        "knot": [
            { "cmd": "conf-begin", "zone": zone },
            { "cmd": cmd, "section": "zone", "item": "domain", "data": zone },
            { "cmd": "conf-commit", "zone": zone },
        ],
    })
}

/// Which Knot servers a delegation config goes to.
#[derive(Clone, Copy)]
pub enum Agent {
    Master,
    Slave,
}

/// The zone's config on the master (who to notify) or the slaves (who their
/// master is), plus its ACLs.
pub fn delegate(zone: &str, cmd: &str, agent: Agent, servers: &KnotServers) -> Value {
    let (agent_type, item, peers, acls) = match agent {
        Agent::Master => (
            "master",
            "notify",
            &servers.master.notify,
            &servers.master.acl,
        ),
        Agent::Slave => ("slave", "master", &servers.slave.master, &servers.slave.acl),
    };
    let entry = |mut query: Value| {
        query["cmd"] = cmd.into();
        query["section"] = "zone".into();
        query["zone"] = zone.into();
        query
    };
    let mut knot = vec![json!({ "cmd": "conf-begin" })];
    knot.push(entry(
        json!({ "item": "file", "data": format!("{zone}.zone"), "identifier": zone }),
    ));
    knot.push(entry(
        json!({ "item": "serial-policy", "data": "dateserial" }),
    ));
    knot.push(entry(
        json!({ "item": "module", "data": "mod-stats/default" }),
    ));
    knot.extend(
        peers
            .iter()
            .map(|peer| entry(json!({ "item": item, "data": peer }))),
    );
    knot.extend(
        acls.iter()
            .map(|acl| entry(json!({ "item": "acl", "data": acl }))),
    );
    knot.push(json!({ "cmd": "conf-commit" }));
    json!({ "agent": { "agent_type": [agent_type] }, "knot": knot })
}

fn zone_entry(cmd: &str, record: &Record) -> Value {
    let rdata = record.rdata.clone().unwrap_or_default();
    // Quote TXT data so Knot keeps its spaces and double quotes.
    let data = if record.record_type.as_deref() == Some("TXT") {
        Value::String(rdata).to_string()
    } else {
        rdata
    };
    json!({
        "cmd": cmd,
        "zone": record.zone,
        "owner": record.owner,
        "rtype": record.record_type,
        "ttl": record.ttl,
        "data": data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::meta::{Master, Slave};

    /// Removes an A record and adds a TXT record.
    #[test]
    fn zone_output() {
        let a = record("A", "192.0.2.1");
        let txt = record("TXT", r#"say "hi""#);
        let message = super::zone("example.id", &[(ZONE_UNSET, &a), (ZONE_SET, &txt)]);
        assert_eq!(
            message,
            json!({
                "agent": { "agent_type": ["master"] },
                "knot": [
                    { "cmd": "zone-begin", "zone": "example.id" },
                    { "cmd": "zone-unset", "zone": "example.id", "owner": "www",
                      "rtype": "A", "ttl": "3600", "data": "192.0.2.1" },
                    { "cmd": "zone-set", "zone": "example.id", "owner": "www",
                      "rtype": "TXT", "ttl": "3600", "data": r#""say \"hi\"""# },
                    { "cmd": "zone-commit", "zone": "example.id" },
                ],
            })
        );
    }

    fn record(rtype: &str, rdata: &str) -> Record {
        Record {
            id: 1,
            owner: Some("www".into()),
            rdata: Some(rdata.into()),
            zone: Some("example.id".into()),
            record_type: Some(rtype.into()),
            ttl: Some("3600".into()),
        }
    }

    #[test]
    fn delegate_output() {
        let servers = KnotServers {
            master: Master {
                notify: vec!["slave1".into()],
                acl: vec!["slave1".into()],
            },
            slave: Slave {
                master: vec!["master1".into()],
                acl: vec!["master1".into()],
            },
        };
        let entry = |item: &str, data: &str| {
            json!({ "item": item, "data": data, "cmd": CONF_SET, "section": "zone",
                    "zone": "example.id" })
        };
        let common = |peer: (&str, &str), acl: &str| {
            vec![
                json!({ "cmd": "conf-begin" }),
                json!({ "item": "file", "data": "example.id.zone", "identifier": "example.id",
                        "cmd": CONF_SET, "section": "zone", "zone": "example.id" }),
                entry("serial-policy", "dateserial"),
                entry("module", "mod-stats/default"),
                entry(peer.0, peer.1),
                entry("acl", acl),
                json!({ "cmd": "conf-commit" }),
            ]
        };
        assert_eq!(
            super::delegate("example.id", CONF_SET, Agent::Master, &servers),
            json!({ "agent": { "agent_type": ["master"] },
                    "knot": common(("notify", "slave1"), "slave1") })
        );
        assert_eq!(
            super::delegate("example.id", CONF_SET, Agent::Slave, &servers),
            json!({ "agent": { "agent_type": ["slave"] },
                    "knot": common(("master", "master1"), "master1") })
        );
    }
}
