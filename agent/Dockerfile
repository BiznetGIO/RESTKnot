# Match the hosts the agent runs on (Rocky Linux 9).
#
# Compose mounts the host's `/usr/lib64` over the container's, to reach the
# host's `libknot` and its dependencies. That mount also replaces the
# container's dynamic loader and libc, so the image must use the same glibc
# as the host. Debian images break here (exit 139, `GLIBC_PRIVATE` errors),
# and Alpine (musl) can't load the host's glibc-built `libknot` at all.
FROM docker.io/rockylinux/rockylinux:9

COPY --from=ghcr.io/astral-sh/uv:0.13.9 /uv /bin/

# Use a uv-managed, self-contained Python kept outside `/usr/lib64`,
# so the host mount can't hide it. Rocky's own Python lives in `/usr/lib64`.
ENV UV_PYTHON_INSTALL_DIR=/opt/python \
    UV_PYTHON_PREFERENCE=only-managed \
    UV_COMPILE_BYTECODE=1 \
    UV_LINK_MODE=copy

WORKDIR /dnsagent

# leverage Docker cache
COPY uv.lock pyproject.toml /dnsagent/

# downloads the Python `requires-python` asks for.
# `confluent-kafka` wheels bundle librdkafka, no build tools needed.
# `tzdata` (timezones) already comes with the base image.
RUN uv sync --locked --no-dev

# activate virtualenv
ENV PATH="/dnsagent/.venv/bin:$PATH"

ARG VCS_REVISION
RUN echo "$VCS_REVISION" > version

COPY . /dnsagent

# check build version
RUN cat /dnsagent/version

ENV PYTHONPATH="/dnsagent"
CMD ["python3", "dnsagent/start.py"]
