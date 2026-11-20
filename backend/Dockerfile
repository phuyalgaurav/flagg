FROM ghcr.io/astral-sh/uv:0.11.8 AS uv
FROM python:3.13-slim

WORKDIR /app
COPY --from=uv /uv /usr/local/bin/uv
COPY pyproject.toml uv.lock ./
RUN uv sync --locked --no-dev --no-install-project

COPY flagg flagg
COPY platform_api platform_api
COPY manage.py .
ENV PATH="/app/.venv/bin:$PATH" PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1

USER 10001:10001
EXPOSE 8000
CMD ["gunicorn", "flagg.wsgi:application", "--bind", "0.0.0.0:8000", "--workers", "3", "--timeout", "25"]
