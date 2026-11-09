<!-- kb_id: meta-upgrade-guide | version: 1.0 | status: active | added: 2026-07-19 -->

# How to upgrade this knowledge base

## Add a new lesson

1. Copy `_meta/templates/lesson_notebook_stub.ipynb` and `lesson_py_stub.py`.
2. Place under the right `lessons/` folder with a numbered prefix: `01_topic.py`.
3. Add header comment with `kb_id`, `version`, `status`, `added`.
4. Link from subcategory `README.md`.
5. Register in `MANIFEST.yaml`.
6. Append `CHANGELOG.md`; bump `VERSION` patch (or minor if new subcategory).

## Replace a lesson

1. Move old files to `_archive/` (keep names).
2. Add a one-line note at top of archived file: `Superseded by path/to/new`.
3. Create new lesson (optionally bump filename version: `01_topic_v2.py`).
4. Update README + MANIFEST (`status: archived` on old entry).

## Add interview questions

1. Append to existing `interview/questions.md` (preferred) or create leveled files.
2. Use the Q template in `_meta/templates/interview_question_stub.md`.
3. Update MANIFEST counts / changelog.

## Taxonomy change (MAJOR)

1. Write `z-plans/NNN-restructure-*.md`.
2. Move folders carefully; leave redirect stubs in old README paths if links exist.
3. Bump MAJOR version.
