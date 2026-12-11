# Deployment Steps

The complete steps of the deployment process available as Ansible playbooks in `docs/examples`.

## Prepare the production image

Build the image from `api/`:

```console
$ cd api/

$ podman build -t restknot-api:latest \
    --build-arg BUILD_HASH="$(git rev-parse --short HEAD)" \
    --build-arg BUILD_DATE="$(date -u +%Y-%m-%dT%H:%M:%SZ)" .
```

`restknot-api` needs a `config.yml` file to run (see `api/config.example.yml`).
The image runs the `/api` binary and reads `/config.yml` by default, so mount
your production version there, or set `RESTKNOT_CONFIG_FILE` to another path.

## Configuration

`restknot-api` is configured with environment variables. Each one can also be
passed as a command-line flag, e.g. `--port 8000`.

| Variable               | Description                                                                           | Example                                                   |
| ---------------------- | ------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| `ENV`                  | `dev`, `staging`, or `production`. Swagger UI and ReDoc are disabled in `production`. | `production`                                              |
| `BASE_URL`             | The IP address to listen on.                                                          | `0.0.0.0`                                                 |
| `PORT`                 | The port to listen on.                                                                | `8000`                                                    |
| `UTC_OFFSET`           | The local timezone, used for the SOA serial date.                                     | `+07:00`                                                  |
| `DATABASE_URL`         | The CockroachDB (or PostgreSQL) URL. URL-encode special characters in the password.   | `postgresql://root@10.0.0.1:26257/knotdb?sslmode=disable` |
| `RESTKNOT_API_KEY`     | The key clients must send in the `X-API-Key` header.                                  |                                                           |
| `RESTKNOT_KAFKA_TOPIC` | The Kafka topic the agents consume. Must match the agents' `RESTKNOT_KAFKA_TOPIC`.    | `domaindata`                                              |
| `RESTKNOT_CONFIG_FILE` | The Kafka brokers and Knot servers. Defaults to `config.yml`.                         | `/config.yml`                                             |
| `DEFAULT_SOA_RDATA`    | The SOA RDATA of new zones, without the serial.                                       | `one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400`   |
| `DEFAULT_NS`           | The name servers of new zones, separated by spaces.                                   | `one.dns.id. two.dns.id.`                                 |

A `compose.yml` service for the API looks like this:

```yaml
services:
  restknot-api:
    image: biznetgio/restknot-api:latest
    ports:
      - "8000:8000"
    environment:
      ENV: production
      BASE_URL: 0.0.0.0
      PORT: 8000
      UTC_OFFSET: "+07:00"
      DATABASE_URL: postgresql://root@10.0.0.1:26257/knotdb?sslmode=disable
      RESTKNOT_API_KEY: change-me
      RESTKNOT_KAFKA_TOPIC: domaindata
      DEFAULT_SOA_RDATA: one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400
      DEFAULT_NS: one.dns.id. two.dns.id.
    volumes:
      - ./config.yml:/config.yml:ro
```

## Prepare the required files

Before running the playbooks you have to create a folder named `configs`
with the required files, then modify them to match your production
environment:

- `compose.yml` for `restknot-api`: start from the one in
  [Configuration](#configuration). Add the database and Kafka if they run on
  the same node; see `docs/examples/` for Kafka and CockroachDB services.
- `compose.yml` for `restknot-agent`: start from `agent/compose.example.yml`.
- `config.yml` holds application configurations, mainly a list of Knot servers and a list of Kafka brokers. See `api/config.example.yml`.
- `knot.conf` serves as a configuration for the Knot DNS server. See
  `knot.conf.master` and `knot.conf.slave` in `docs/examples/`.
- `schema.sql` used to define the DB schema. Copy it from `api/schema.sql`.
- (Optional) `kowl.yml` file for Kafka viewer.

The most important thing you have to pay attention to is `RESTKNOT_AGENT_TYPE`,
it will not work if you set it to `slave` but the app runs on the `master` node.

## Get the keys of your machines

- Put the key of your machine in one directory .e.g `~/ssh-keys/`
- Point the ansible to those keys .e.g

```yaml
all:
  vars:
    ansible_private_key_file: "~/ssh-keys/vm-key.pem"
```

## Play the Playbook

```console
$ # initial setup for machine
$ ansible-playbook initial-setups.yml --forks=10 -v

$ # prepare the machine for restknot-api
$ ansible-playbook setup-api.yml --forks=10 -v

$ # test one the playbook to of the nodes
$ ansible-playbook setup-agent.yml --forks=10 --extra-vars="target_host=10.0.0.3" -v

$ # prepare the machine for restknot-agent
$ ansible-playbook setup-agent.yml --forks=10 -v
```

## Basic Deployment Architecture

![A basic deployment architecture.](img/basic-deployment.png)

_A basic deployment architecture._

There are many possible forms in the deployment. But the most basic is using a
two-node. The first node is going to host `restknot-api`,
`database`, and `message broker`. The second node is hosting `Knot DNS server (knotd)` and `restknot-agent`.

The three components in the first node can be run using a docker container. You
can use the `compose.yml` in [Configuration](#configuration) as a starting point. For the
second node, it's advised that you install the `knot server` locally, then you
can use `agent/compose.example.yml` for the `agent`.
