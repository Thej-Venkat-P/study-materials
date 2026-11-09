"""kb_id: docker-pg-connect | version: 1.0 | status: active | added: 2026-07-19

Connect to the compose Postgres from Jupyter / Python lessons.
"""

from __future__ import annotations

import os

from sqlalchemy import create_engine, text


def get_engine():
    url = os.environ.get(
        "DATABASE_URL",
        "postgresql://study:study@localhost:5432/study",
    )
    return create_engine(url)


def smoke_test() -> None:
    engine = get_engine()
    try:
        with engine.connect() as conn:
            n = conn.execute(text("SELECT COUNT(*) FROM customers")).scalar()
            print(f"Connected OK — customers={n}")
    except Exception as exc:  # noqa: BLE001
        print("Could not connect to Postgres.")
        print("Start the stack: docker compose up -d postgres")
        print(f"Detail: {exc}")
        raise SystemExit(1) from exc


if __name__ == "__main__":
    smoke_test()
