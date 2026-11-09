<!-- kb_id: meta-schema | version: 1.0 | status: active | added: 2026-07-19 -->

# Knowledge Base Schema

## Identifiers

- `kb_id`: stable slug, e.g. `py-adv-decorators`, `cs-db-normalization`
- `version`: content version of that artifact (independent of KB semver)
- `status`: `active` | `draft` | `archived`
- `added` / `updated`: ISO dates

## Layout contract

Every subcategory:

```
<sub>/
  README.md
  lessons/     # *.ipynb + companion *.py
  interview/   # questions.md (+ optional answer_keys.md later)
  visuals/     # diagrams, saved figures
  _archive/    # superseded material only
```

## Upgrade rules

1. Never delete active knowledge — archive instead.
2. Register every lesson/Q-bank in `MANIFEST.yaml`.
3. Append `CHANGELOG.md`; bump root `VERSION` appropriately.
4. Large waves get a plan under `z-plans/NNN-*.md` first.
