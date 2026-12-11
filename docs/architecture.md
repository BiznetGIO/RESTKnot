# Architecture

## Code Base

There are two top level component of RestKnot. First is `restknot-api` which
exposes the REST API to be consumed by the client. The app is written in Rust,
built on top of [Axum](https://github.com/tokio-rs/axum). If you want to
familiarize yourself with the codebase, the best way to start is the handlers
(`api/src/handlers`). Each handler calls a service (`api/src/services`), which
holds the logic, and a repo (`api/src/repos`), which talks to the database.
`domain.rs` acts as an entry point after user registration (`user.rs`). It
serves the creation of new zone and default records. The Knot commands sent to
the broker are built in `api/src/services/command.rs`.

The second component is the `agent`. It receives a JSON message from the
broker, parses it then sends a command to the Knot server via
`libknot.py`. It's a simple app and the main entry point is `agent/dnsagent/start.py`.

## The Ecosystem

This part describes how `resknot-api` talks to `resknot-agent` and other
applications. You can also see the [Basic Deployment Architecture](deploy.md#basic-deployment-architecture) to learn the basic form of RESTKnot
deployment.

![A whole ecosystem.](img/architecture.png)

_A whole ecosystem._

To learn how each application talks with each other, let's start with a request
from the `client`. Such as asking for new zone creation. The request is a REST API call
that is exposed by `restknot-api`. While interacting with `client`, it also
talks with `database` to store and retrieves new zones, user, etc. Then the
`restknot-api` send a JSON message to `message broker`.

![Knot DNS master-slave](img/knot-master-slave.png)

_Knot DNS master-slave_

In turn, The `broker` pushes the message to all `resknot-agent`
(including the slaves). The `agent` parses the message and send a command to
`Knot DNS server` using `libknot.py`

For creating a new zone. `resknot-api` will send 4 messages. The first message
contains data to create zone config, it will be consumed by both `master` and
`slave` agent.

<details>
<summary><a>first message</a></summary>

```json
{
  "agent": {
    "agent_type": [
      "master",
      "slave"
    ]
  },
  "knot": [
    {
      "cmd": "conf-begin",
      "zone": "example.com"
    },
    {
      "cmd": "conf-set",
      "section": "zone",
      "item": "domain",
      "data": "example.com"
    },
    {
      "cmd": "conf-commit",
      "zone": "example.com"
    }
  ]
}
```

</details>

The second message contains data to create default records (SOA, NS,
CNAME). It's only consumed by `master`.

<details>
<summary><a>second message</a></summary>

```json
{
  "agent": {
    "agent_type": [
      "master"
    ]
  },
  "knot": [
    {
      "cmd": "zone-begin",
      "zone": "example.com"
    },
    {
      "cmd": "zone-set",
      "zone": null,
      "owner": "@",
      "rtype": "SOA",
      "ttl": "3600",
      "data": "one.dns.id. hostmaster.dns.id. 20 ..."
    },
    {
      "cmd": "zone-set",
      "zone": null,
      "owner": "@",
      "rtype": "NS",
      "ttl": "3600",
      "data": "one.dns.id."
    },
    {
      "//": "some messages omitted for brevity"
    },
    {
      "cmd": "zone-commit",
      "zone": "example.com"
    }
  ]
}
```

</details>

The third message sets the zone's config on the `master`: its zone file,
`serial-policy`, the stats module, who to `notify`, and the `acl`. The fourth
message carries the same config for the `slave`, except `notify` is replaced by
`master`. Each message only reaches the agents named in `agent_type`. This is
why we have to set `RESTKNOT_AGENT_TYPE` correctly. Otherwise, the zone can not
be created.

<details>
<summary><a>third message</a></summary>

```json
{
  "agent": {
    "agent_type": [
      "master"
    ]
  },
  "knot": [
    {
      "cmd": "conf-begin"
    },
    {
      "item": "file",
      "data": "example.com.zone",
      "identifier": "example.com",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "item": "serial-policy",
      "data": "dateserial",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "item": "module",
      "data": "mod-stats/default",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "item": "notify",
      "data": "slave1",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "//": "`notify` slave2, then `acl` slave1 and slave2, omitted for brevity"
    },
    {
      "cmd": "conf-commit"
    }
  ]
}
```

</details>

The `notify`, `master`, and `acl` values come from `knot_servers` in
`config.yml`, and must match the remotes and ACLs defined in `knot.conf`. To
learn more, take a look at `knot.conf.master` and `knot.conf.slave` in
`docs/examples/`.

<details>
<summary><a>fourth message</a></summary>

```json
{
  "agent": {
    "agent_type": [
      "slave"
    ]
  },
  "knot": [
    {
      "cmd": "conf-begin"
    },
    {
      "//": "`file`, `serial-policy`, and `module` as in the third message"
    },
    {
      "item": "master",
      "data": "master1",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "item": "acl",
      "data": "master1",
      "cmd": "conf-set",
      "section": "zone",
      "zone": "example.com"
    },
    {
      "cmd": "conf-commit"
    }
  ]
}
```

</details>

If we look closely at the figure above. Message broker pushing the message to all
`agent` (represented by a straight line). In zone creation example, all the zone
config data is sent to all `agent`. This is due to the fact that `knot DNS slaves` can't create zone config automatically, so the `agent` there for it.

After the config is created in the `slaves`. It starts talking with `master` via
`AXFR` to receive zone's records and updates (represented by dotted line). But
before any zone's config is created, The `slave` can't do anything.

If config creation is done automatically in the `slaves` via `AXFR` maybe we
can get rid of the `agent` in the `slaves` entirely.
