# Contributing

## General Contribution

For general rule regarding contribution to BiznetGio projects. See [BiznetGio Contributing Guide](https://biznetgio.github.io/guide/contrib-guide/)

## Running the project locally

Below is the description of each step needed to run the project locally.
To try the command directly in order, see our playbook examples in `docs/examples`.

### RESTKnot API

Production runs CockroachDB v19.1.3. Docker Hub only keeps images from v22.1
onward, so `api/Dockerfile.cockroach` builds one from the official binary.

The API is written in Rust. Install [mise](https://mise.jdx.dev/); it installs
the tools and sets the environment variables the API needs. The Rust toolchain
is pinned in `api/rust-toolchain.toml`.

Clone the project <https://github.com/BiznetGIO/RESTKnot/>, then go to the API directory:

```console
$ cd api/

$ # secrets: set `DATABASE_URL`
$ cp .env.example .env

$ # the Kafka brokers and Knot servers
$ cp config.example.yml config.local.yml

$ # Start Kafka and the local db (the db is seeded on its first run)
$ podman compose -f compose.local.yml up -d --build zookeeper kafka console db db-init

$ mise run start
```

The non-secret settings (`PORT`, `RESTKNOT_API_KEY`, `DEFAULT_SOA_RDATA`, ...)
live in `api/.mise/config.toml`. See [Configuration](../deploy.md#configuration)
for the full list.

Ensure the app is running by checking the `/health` endpoint.
The API documentation is served at `/swagger` and `/redoc`.

```console
$ curl http://127.0.0.1:8000/health
```

Before sending changes, run `mise run check` to format, lint, and test the code.

To build the container image:

```console
$ mise run build-image
```

### Broker

For RESTKnot API to communicate with RESTKnot Agent, they need a
broker. We use `Kafka` for the broker.

See `docs/example` to run Zookeeper and Kafka. The examples contain
configuration to run multiple Kafka with single Zookeeper or multiple Kafka with
multiple Zookeeper.

### RESTKnot Agent

To build the agent:

```console
$ cd agent/

$ # build the image
$ mise run image-build

$ # run the image (see `agent/compose.yml`)
$ mise run image-start
```

Set appropriate configurations. Take a look at `agent/compose.example.yml`.

## Basic Workflow

To test that all component works together, or to get an insight into how knot
works. See [Basic Workflow](../howto.md#basic-workflow)

## Releasing

To create a release. Run the following steps.

- Run linting `mise run check`. To check if the codebase adheres to the rules.
- Update the CHANGELOG.
- Update version numbers using `mise run bump_version <old-version> <new-version>`. It updates `api/Cargo.toml`, `api/Cargo.lock`, `api/version`, and `agent/compose.example.yml`.
- Create a commit with a message format: `v[0-9]+.[0-9]+.[0-9]+`, and push it to a feature branch (as a pull request).
- Wait for a check to pass, merge the specified pull request to the master branch.
- Wait for a check to pass, create a release tag from GitHub UI, then copy the appropriate CHANGELOG to the release page.
