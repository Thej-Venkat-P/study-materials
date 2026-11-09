# Docker Practice Stack

Run SQL practice (Postgres) and Python/notebook practice (JupyterLab) without installing everything on the host.

## Quick start

```bash
cd /path/to/study_materials
cp .env.example .env   # optional — defaults already work
docker compose up --build
```

| Service | URL / command | Purpose |
|---------|----------------|---------|
| JupyterLab | http://localhost:8888 | Run `.ipynb` / `.py` lessons |
| Adminer | http://localhost:8080 | Browser SQL UI |
| Postgres | `localhost:5432` | SQL engine with seeded ecommerce schema |

### Adminer login
- System: **PostgreSQL**
- Server: **postgres** (from compose network) — if connecting from host machine use **localhost**
- Username: `study`
- Password: `study`
- Database: `study`

### psql from terminal
```bash
docker compose exec postgres psql -U study -d study
```

## Seeded practice schema

Tables: `customers`, `products`, `orders`, `order_items`  
View: `v_order_totals`  

Matches lessons under `01-core-cs/databases/lessons/` (SQL fundamentals → windows).

Try:
```sql
SELECT c.name, COUNT(o.order_id) AS n_orders
FROM customers c
LEFT JOIN orders o ON o.customer_id = c.customer_id
GROUP BY c.name
ORDER BY n_orders DESC;
```

More drills: `docker/sql-practice/drills.sql`

## Python ↔ Postgres from Jupyter

```python
import os
import pandas as pd
from sqlalchemy import create_engine

engine = create_engine(os.environ["DATABASE_URL"])
df = pd.read_sql("SELECT * FROM v_order_totals LIMIT 10", engine)
df.head()
```

Helper module: `docker/sql-practice/pg_connect.py`

## Stop / reset

```bash
docker compose down          # keep DB volume
docker compose down -v       # wipe seeded DB volume and re-init next up
```

## Notes
- The repo is bind-mounted into Jupyter at `/workspace` — edits persist on the host.
- Jupyter token/password are empty for local study only — **do not expose to the public internet**.
- First `up --build` downloads images and installs Python deps (can take several minutes).
