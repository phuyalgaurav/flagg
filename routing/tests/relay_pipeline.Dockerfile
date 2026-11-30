FROM ghcr.io/astral-sh/uv:0.11.8 AS uv
FROM ubuntu:24.04

RUN apt-get update -qq     && DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends         ca-certificates iproute2 nftables postgresql python3-venv wireguard-tools     && rm -rf /var/lib/apt/lists/*
COPY --from=uv /uv /usr/local/bin/uv
WORKDIR /opt/backend
COPY pyproject.toml uv.lock ./
RUN uv sync --locked --no-dev --no-install-project
ENV PYTHONDONTWRITEBYTECODE=1
