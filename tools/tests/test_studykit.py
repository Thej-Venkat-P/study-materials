"""Tests for the studykit helper package used inside lessons."""

import matplotlib
import matplotlib.pyplot as plt
import pandas as pd
import pytest

from studykit import exercises, sql, style, viz


def test_style_forces_readable_white_background():
    style.use()
    assert matplotlib.rcParams["figure.facecolor"] == "white"
    assert matplotlib.rcParams["axes.prop_cycle"].by_key()["color"][0] == style.PALETTE["blue"]


@pytest.mark.parametrize(
    "draw",
    [
        lambda: viz.flowchart(
            {"start": {"xy": (0, 3), "shape": "round"}, "cond": {"xy": (0, 1.5), "shape": "diamond", "text": "i < 3?"},
             "body": {"xy": (0, 0), "text": "i += 1"}},
            [("start", "cond"), ("cond", "body", "yes"), ("body", "cond", "loop", 0.6),
             {"points": [(-1.3, 0), (-2.0, 0), (-2.0, 1.5), (-1.3, 1.5)], "label": "repeat", "label_xy": (-2.4, 0.75)}],
        ),
        lambda: viz.array_frames([2, 1, 5, 1], [{"window": (0, 1), "pointers": {"L": 0, "R": 1}, "note": "sum=3"},
                                               {"window": (1, 2), "pointers": {"L": 1, "R": 2}}, {"pointers": {"L": 3, "R": 3}}]),
        lambda: viz.table_match([{"id": 1, "name": "a"}, {"id": 2, "name": "b"}], pd.DataFrame({"cid": [1, 3], "total": [9.5, None]}),
                                "id", "cid", how="left"),
        lambda: viz.memory_diagram([("a", 1), ("b", 1), ("c", 2)], {1: "list [1, 2]", 2: "int 7"}),
        lambda: viz.gantt([("P1", 0, 3, "P1"), ("P2", 3, 5), ("P1", 5, 6)]),
        lambda: viz.heap_diagram([1, 3, 2, 7, 4], highlight=[0]),
        lambda: viz.graph([("A", "B", 4), ("B", "C", 1), ("A", "C", 7)], highlight_edges=[("B", "C")]),
        lambda: viz.tree([3, 9, 20, None, None, 15, 7], highlight=[20]),
        lambda: viz.tree(("f(3)", [("f(2)", ["f(1)", "f(0)"]), "f(1)"]), dim=["f(1)"]),
        lambda: viz.tree([]),
        lambda: viz.array_frames([3, 1, 2], [{"label": "before"}, {"values": [1, 3, 2], "mark": {0: "#FDE3C8", 1: "#FDE3C8"}, "label": "swap"}]),
        lambda: viz.dp_table([[0, 1, 2], [1, None, None]], row_labels="-a", col_labels="-ab", highlight=[(1, 1)], reads=[(0, 0), (0, 1), (1, 0)]),
        lambda: viz.dp_table([0, 1, float("inf")], path=[(0, 0)]),
    ],
)
def test_viz_functions_return_a_figure(draw):
    fig, ax = draw()
    assert isinstance(fig, matplotlib.figure.Figure)
    fig.canvas.draw()  # actually render, catching layout/patch errors
    plt.close(fig)


@pytest.fixture()
def conn():
    c = sql.connect()
    sql.run_script(c, """
        CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT, score REAL);
        INSERT INTO t VALUES (1, 'a', 1.5), (2, 'b', 2.25), (3, 'c', NULL);
    """)
    return c


def test_run_sql_returns_dataframe_or_none(conn):
    df = sql.run_sql(conn, "SELECT name FROM t ORDER BY id")
    assert list(df["name"]) == ["a", "b", "c"]
    assert sql.run_sql(conn, "UPDATE t SET score = 3 WHERE id = 3") is None
    assert sql.tables(conn) == ["t"]
    assert list(sql.schema(conn, "t")["name"]) == ["id", "name", "score"]


def test_check_query_feedback(conn, capsys):
    expected = pd.DataFrame({"name": ["a", "b"], "score": [1.5, 2.25]})
    assert sql.check_query(conn, "SELECT score, name FROM t WHERE score IS NOT NULL", expected)  # column order free
    assert not sql.check_query(conn, "SELECT name, score FROM t", expected)  # wrong row count
    assert not sql.check_query(conn, "SELEC nonsense", expected)  # SQL error, no exception
    assert not sql.check_query(conn, "-- write your query here\n", expected)  # not attempted
    assert not sql.check_query(conn, "SELECT name, score FROM t WHERE id IN (2, 1) ORDER BY id DESC", expected, ordered=True)
    out = capsys.readouterr().out
    assert "✓" in out and "SQL error" in out and "not attempted" in out


def test_shop_db_is_consistent_and_has_its_edge_cases():
    from studykit.datasets import shop_db

    c = shop_db()
    assert c.execute("PRAGMA foreign_key_check").fetchall() == []
    counts = {t: c.execute(f"SELECT COUNT(*) FROM {t}").fetchone()[0] for t in sql.tables(c)}
    assert counts == {"categories": 8, "customers": 8, "employees": 6, "order_items": 16,
                      "orders": 10, "payments": 9, "products": 12, "reviews": 7}
    never_ordered = c.execute("SELECT name FROM customers WHERE customer_id NOT IN (SELECT customer_id FROM orders)").fetchall()
    assert never_ordered == [("George Brown",), ("Hana Sato",)]
    # payments always match item totals for delivered orders (the data tells a consistent story)
    rows = c.execute("""
        SELECT o.order_id, i.total, COALESCE(p.paid, 0)
        FROM orders o
        JOIN (SELECT order_id, SUM(quantity * unit_price) AS total FROM order_items GROUP BY order_id) i USING (order_id)
        LEFT JOIN (SELECT order_id, SUM(amount) AS paid FROM payments GROUP BY order_id) p USING (order_id)
        WHERE o.status IN ('delivered', 'shipped')""").fetchall()
    assert all(abs(total - paid) < 1e-9 for _id, total, paid in rows)


def test_exercise_checks_never_raise(capsys):
    def square(x):
        return x * x

    def wrong(x):
        return x + x

    def todo(x):
        raise NotImplementedError

    def boom(x):
        raise ValueError("bad")

    assert exercises.check(square, [(2, 4), ((3,), 9), ((1.5,), 2.25)])
    assert not exercises.check(wrong, [(3, 9)])
    assert not exercises.check(todo, [(1, 1)])
    assert not exercises.check(boom, [(1, 1)])
    assert exercises.check(lambda a, b=1: a * b, [((2,), {"b": 3}, 6)], name="kw")
    assert exercises.check_value(0.1 + 0.2, 0.3)
    assert not exercises.check_value(..., 3)
    out = capsys.readouterr().out
    assert "not attempted" in out and "ValueError" in out


def test_check_statement_runs_dml_then_verifies(capsys):
    import pandas as pd

    from studykit import sql

    def fresh():
        conn = sql.connect()
        sql.run_script(conn, "CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT); INSERT INTO t VALUES (1, 'a');")
        return conn

    expected = pd.DataFrame({"id": [1, 2], "name": ["a", "b"]})
    verify = "SELECT id, name FROM t ORDER BY id"
    assert not sql.check_statement(fresh(), "-- nothing yet", verify, expected)
    assert "not attempted" in capsys.readouterr().out
    assert sql.check_statement(fresh(), "INSERT INTO t VALUES (2, 'b');", verify, expected)
    assert not sql.check_statement(fresh(), "INSERT INTO t VALUES (2, 'x');", verify, expected)
    assert not sql.check_statement(fresh(), "INSERT INTO nowhere VALUES (1);", verify, expected)
    assert "SQL error" in capsys.readouterr().out


def test_check_compares_numpy_arrays():
    import numpy as np

    from studykit.exercises import check, check_value

    assert check_value(np.array([1.0, 2.0]), [1.0, 2.0 + 1e-9])
    assert check_value(np.array([[1, 2], [3, 4]]), np.array([[1, 2], [3, 4]]))
    assert not check_value(np.array([1, 2, 3]), [1, 2])
    assert check(lambda v: np.asarray(v) * 2, [(([1, 2],), [2, 4])])


def test_check_accepts_real_eigenvalues_returned_as_complex():
    import numpy as np

    from studykit.exercises import check_value

    assert check_value(np.array([3 + 0j, 1 + 0j]), [3, 1])
    assert not check_value(np.array([3 + 1j]), [3])


def test_style_use_hides_paths_in_warnings():
    import warnings

    from studykit import style

    style.use()
    text = warnings.formatwarning("divide by zero", RuntimeWarning, "/some/where/site-packages/x/core.py", 12)
    assert text == "core.py:12: RuntimeWarning: divide by zero\n"


def test_check_value_placeholder_inside_a_container_is_not_attempted(capsys):
    from studykit.exercises import check_value

    assert not check_value([1, ...], [1, 2], name="pair")
    assert not check_value({"a": ...}, {"a": 1}, name="map")
    out = capsys.readouterr().out
    assert out.count("not attempted yet") == 2 and "✗" not in out


def test_flowchart_labels_of_a_bent_edge_pair_sit_outside_the_arcs():
    nodes = {"x": {"xy": (0, 0), "text": "x"}, "y": {"xy": (0, -3), "text": "y"}}
    fig, ax = viz.flowchart(nodes, [("x", "y", "down", 0.3), ("y", "x", "up", 0.3)])
    pos = {t.get_text(): t.get_position() for t in ax.texts if t.get_text() in ("down", "up")}
    # the down arc bulges left and the up arc right; each label goes on its arc's outer side
    assert pos["down"][0] < -0.45 and pos["up"][0] > 0.45
    plt.close(fig)


def test_array_frames_rejects_rows_of_the_wrong_length():
    with pytest.raises(ValueError, match="expected 3"):
        viz.array_frames([3, 1, 2], [{"values": [1, 2]}])


def test_class_diagram_sizes_boxes_to_their_text_and_rejects_unknown_relations():
    classes = {
        "Vehicle": {"xy": (2, 3), "kind": "abstract", "fields": ["plate: str"], "methods": ["size() -> Size"]},
        "Car": {"xy": (1, 1.4)},
        "Truck": {"xy": (3, 1.4), "methods": ["a_much_longer_method_name(argument) -> Result"]},
    }
    fig, ax = viz.class_diagram(classes, [("Car", "Vehicle", "inherits"), ("Truck", "Vehicle", "inherits", "is a")])
    texts = {t.get_text() for t in ax.texts}
    assert {"«abstract»", "Vehicle", "plate: str", "is a"} <= texts
    fig.canvas.draw()
    long_line = next(t for t in ax.texts if t.get_text().startswith("a_much_longer"))
    right = ax.transData.inverted().transform(long_line.get_window_extent())[1][0]
    assert right <= viz._class_box("Truck", classes["Truck"])["right"]
    with pytest.raises(ValueError, match="unknown relation"):
        viz.class_diagram(classes, [("Car", "Truck", "likes")])
    plt.close("all")
