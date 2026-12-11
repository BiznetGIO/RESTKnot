# Upgrading

## From v0.7 to v0.8

v0.8 replaces the Python (Flask) API with a rewrite in Rust.

### REST API

- **The `/api` prefix is gone.** Every endpoint moved up one level, e.g.
  `/api/domain/add` is now `/domain/add`. The paths after the prefix are
  unchanged.
- `/api/health/all` is now `/health_check`.
- A missing or wrong `X-API-Key` returns `401 Unauthorized`, not `400`.
- Request bodies are still form data, and responses keep the same envelope
  (`code`, `count`, `data`, `status`, `message`).
- New: `/ping`, and the API documentation at `/swagger` and `/redoc`.

### Configuration

| v0.7                                                                | v0.8           | Notes                                                                            |
| ------------------------------------------------------------------- | -------------- | -------------------------------------------------------------------------------- |
| `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASSWORD`, `DB_NAME`, `DB_SSL` | `DATABASE_URL` | See [Database URL](#database-url).                                               |
| `APP_HOST`                                                          | `BASE_URL`     | The IP address to listen on, e.g. `0.0.0.0`.                                     |
| `APP_PORT`                                                          | `PORT`         | Required. The v0.7 image always listened on `5000`.                              |
| `FLASK_APP`, `FLASK_DEBUG`, `FLASK_ENV`                             | `ENV`          | Required. `dev`, `staging`, or `production`. `production` disables the API docs. |
| —                                                                   | `UTC_OFFSET`   | Required. The local timezone, used for the SOA serial date, e.g. `+07:00`.       |

The API now fails at startup when a required variable is missing, instead of
failing at the first request. See [Configuration](deploy.md#configuration)
for the full list.

`config.yml` keeps the same format: `brokers` and `knot_servers`.

#### Database URL

Join the old `DB_*` values into one URL:

```
postgresql://<DB_USER>:<DB_PASSWORD>@<DB_HOST>:<DB_PORT>/<DB_NAME>?sslmode=<DB_SSL>
```

For example, a CockroachDB without a password:

```bash
DATABASE_URL='postgresql://root@10.0.0.1:26257/knotdb?sslmode=disable'
```

URL-encode special characters in the password, e.g. `@` as `%40`.

### Container image

- The image runs the `/api` binary instead of Gunicorn.
- Mount `config.yml` at `/config.yml`, not `/restknotapi/config.yml`. The
  v0.7 image also shipped `config.example.yml` as a fallback; v0.8 ships no
  config, so a missing mount fails at startup.
- Publish the port you set in `PORT` (e.g. `8000:8000`), not `5000`.
- The build arguments are `BUILD_HASH` and `BUILD_DATE`, replacing
  `VCS_REVISION`.

The compose service, from v0.7 to v0.8:

```diff
 restknot-api:
-  image: biznetgio/restknot-api:0.7.14
+  image: biznetgio/restknot-api:0.8.0
   ports:
-    - "5000:5000"
+    - "8000:8000"
   environment:
-    DB_HOST: 10.0.0.1
-    DB_PORT: 26257
-    DB_USER: root
-    DB_NAME: knotdb
-    DB_SSL: disable
+    ENV: production
+    BASE_URL: 0.0.0.0
+    PORT: 8000
+    UTC_OFFSET: "+07:00"
+    DATABASE_URL: postgresql://root@10.0.0.1:26257/knotdb?sslmode=disable
     RESTKNOT_API_KEY: change-me
     RESTKNOT_KAFKA_TOPIC: domaindata
     DEFAULT_SOA_RDATA: one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400
     DEFAULT_NS: one.dns.id. two.dns.id.
   volumes:
-    - ./config.yml:/restknotapi/config.yml:ro
+    - ./config.yml:/config.yml:ro
```

### Steps

1. Update your API clients to drop the `/api` prefix.
2. Rewrite the API environment as shown above.
3. Move the `config.yml` mount to `/config.yml`.
4. Replace the image and restart `restknot-api`.
5. Check `GET /health_check` reports `"broker_status": "connected"`.
