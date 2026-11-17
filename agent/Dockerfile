# didn't work with apline
FROM python:3.14-slim-trixie

COPY --from=ghcr.io/astral-sh/uv:0.13.9 /uv /bin/

# use the image's Python, never download one
ENV UV_PYTHON_DOWNLOADS=never \
    UV_COMPILE_BYTECODE=1 \
    UV_LINK_MODE=copy

# working with timezones
# `confluent-kafka` wheels bundle librdkafka, no build tools needed
RUN apt-get update \
    && apt-get install --no-install-recommends --yes tzdata \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /dnsagent

# leverage Docker cache
COPY uv.lock pyproject.toml /dnsagent/

RUN uv sync --locked --no-dev

# activate virtualenv
ENV PATH="/dnsagent/.venv/bin:$PATH"

ARG VCS_REVISION
RUN echo "$VCS_REVISION" > version

COPY . /dnsagent

# check build version
RUN cat /dnsagent/version

ENV PYTHONPATH="${PYTHONPATH}:/dnsagent"
CMD ["python3", "dnsagent/start.py"]
