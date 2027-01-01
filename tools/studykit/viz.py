"""Teaching diagrams drawn with matplotlib.

Every function returns ``(fig, ax)`` so lessons can tweak titles or save images.
Because these are ordinary matplotlib figures, they are stored as images in
executed notebooks and render anywhere (VS Code, JupyterLab, GitHub).

Functions:
    flowchart       boxes, diamonds and arrows (control flow, pipelines)
    array_frames    one row per step of an array algorithm (windows, pointers)
    table_match     two small tables with lines between matching rows (JOINs)
    memory_diagram  names pointing at objects (references, stack vs heap)
    gantt           horizontal bars over time (CPU scheduling, project plans)
    heap_diagram    an array-backed binary heap as a tree plus its array
    graph           a small graph via networkx, with optional highlights
    tree            a binary tree (LeetCode level order) or a nested recursion tree
    dp_table        a dynamic-programming table with the cell being filled and its inputs
    class_diagram   classes with fields, methods and relations (object-oriented design)
"""

from __future__ import annotations

import math
from collections.abc import Mapping, Sequence
from typing import Any

import matplotlib.pyplot as plt
from matplotlib.patches import Circle, FancyArrowPatch, FancyBboxPatch, Polygon, Rectangle

from .style import FILL, PALETTE

EDGE = "#333333"


def _canvas(figsize: tuple[float, float], title: str | None):
    fig, ax = plt.subplots(figsize=figsize)
    ax.set_axis_off()
    if title:
        ax.set_title(title)
    return fig, ax


# --------------------------------------------------------------------------- flowchart
def flowchart(
    nodes: Mapping[str, Mapping[str, Any]],
    edges: Sequence[Sequence[Any]],
    *,
    title: str | None = None,
    figsize: tuple[float, float] = (6, 6),
):
    """Draw a flowchart.

    nodes: ``{"name": {"xy": (x, y), "text": "...", "shape": "box" | "diamond" | "round",
             "w": 2.6, "h": 0.8, "color": "#hex"}}``  (only ``xy`` is required)
    edges: ``[(src, dst), (src, dst, "label"), (src, dst, "label", rad)]`` where ``rad``
           bends the arrow, or a dict for a right-angled route around boxes (loop-backs):
           ``{"points": [(x0, y0), (x1, y1), ...], "label": "repeat", "label_xy": (x, y)}`` —
           a polyline through the given points with an arrowhead at the last one.
    """
    fig, ax = _canvas(figsize, title)
    patches = {}
    default_fill = {"diamond": FILL["yellow"], "round": FILL["green"]}
    for name, spec in nodes.items():
        x, y = spec["xy"]
        shape = spec.get("shape", "box")
        w, h = spec.get("w", 2.6), spec.get("h", 0.8)
        fill = spec.get("color", default_fill.get(shape, FILL["blue"]))
        if shape == "diamond":
            patch = Polygon(
                [(x, y + h * 0.8), (x + w / 2, y), (x, y - h * 0.8), (x - w / 2, y)],
                closed=True, fc=fill, ec=EDGE, lw=1.2,
            )
        else:
            style = "round,pad=0.02,rounding_size=0.35" if shape == "round" else "square,pad=0.02"
            patch = FancyBboxPatch((x - w / 2, y - h / 2), w, h, boxstyle=style, fc=fill, ec=EDGE, lw=1.2)
        ax.add_patch(patch)
        patches[name] = patch
        ax.text(x, y, spec.get("text", name), ha="center", va="center", fontsize=9)
    for edge in edges:
        if isinstance(edge, Mapping):
            pts = [tuple(p) for p in edge["points"]]
            xs_, ys_ = zip(*pts[:-1])
            ax.plot(xs_, ys_, color=EDGE, lw=1.2)
            ax.annotate("", xy=pts[-1], xytext=pts[-2], arrowprops={"arrowstyle": "-|>", "color": EDGE, "lw": 1.2})
            if edge.get("label"):
                lx, ly = edge.get("label_xy", pts[len(pts) // 2])
                ax.text(lx, ly, edge["label"], fontsize=8.5, color=PALETTE["red"], ha="center", va="center")
            continue
        src, dst = edge[0], edge[1]
        label = edge[2] if len(edge) > 2 else None
        rad = float(edge[3]) if len(edge) > 3 else 0.0
        (x1, y1), (x2, y2) = nodes[src]["xy"], nodes[dst]["xy"]
        ax.add_patch(
            FancyArrowPatch(
                (x1, y1), (x2, y2), patchA=patches[src], patchB=patches[dst], arrowstyle="-|>",
                mutation_scale=14, connectionstyle=f"arc3,rad={rad}", color=EDGE, lw=1.2,
            )
        )
        if label:
            # apex of the quadratic Bezier used by arc3 (equal aspect keeps data/display proportional),
            # then nudge the label sideways (perpendicular to the arrow) so it doesn't sit on the line
            dx, dy = x2 - x1, y2 - y1
            lx, ly = (x1 + x2) / 2 + rad * dy / 2, (y1 + y2) / 2 - rad * dx / 2
            norm = math.hypot(dx, dy) or 1.0
            nx_, ny_ = -dy / norm, dx / norm
            if rad:  # a bent edge: push the label outward, the way the arc bulges, so the labels of
                # a pair a→b / b→a end up on opposite outer sides instead of meeting between the arcs
                sign = -1.0 if rad > 0 else 1.0
                nx_, ny_ = nx_ * sign, ny_ * sign
            ha = "left" if nx_ > 0.5 else ("right" if nx_ < -0.5 else "center")
            ax.text(lx + nx_ * 0.18, ly + ny_ * 0.18, label, fontsize=8.5, color=PALETTE["red"], ha=ha, va="center")
    xs = [s["xy"][0] for s in nodes.values()]
    ys = [s["xy"][1] for s in nodes.values()]
    ax.set_xlim(min(xs) - 2.4, max(xs) + 2.4)
    ax.set_ylim(min(ys) - 1.3, max(ys) + 1.3)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- array frames
def array_frames(
    values: Sequence[Any],
    frames: Sequence[Mapping[str, Any]],
    *,
    title: str | None = None,
    cell: float = 0.8,
    figsize: tuple[float, float] | None = None,
):
    """Draw one row per step of an array algorithm.

    Each frame may contain:
        ``window``   (lo, hi) inclusive range to shade
        ``pointers`` {"L": i, "R": j} labels drawn under cells (same index → merged label)
        ``mark``     {index: colour} extra cell colours
        ``note``     text to the right of the row (e.g. "sum = 9")
        ``label``    text to the left (default "step k")
        ``values``   this row's values, same length (e.g. after a swap); default the shared ``values``
    """
    n, rows = len(values), len(frames)
    gap = 1.5
    if figsize is None:
        figsize = (max(6.0, n * cell * 0.95 + 4.5), max(1.8, rows * 1.05 + 0.6))
    fig, ax = _canvas(figsize, title)
    for i in range(n):
        ax.text(i * cell + cell / 2, cell + 0.15, str(i), ha="center", va="bottom", fontsize=7, color="#777777")
    for r, frame in enumerate(frames):
        y = -r * gap
        window = frame.get("window") or (None, None)
        lo, hi = window
        marks = frame.get("mark", {})
        row_values = frame.get("values", values)
        if len(row_values) != n:
            raise ValueError(f"frame {r + 1}: 'values' has {len(row_values)} items, expected {n}")
        for i, v in enumerate(row_values):
            fc = "white"
            if lo is not None and lo <= i <= hi:
                fc = FILL["window"]
            fc = marks.get(i, fc)
            ax.add_patch(Rectangle((i * cell, y), cell, cell, fc=fc, ec=EDGE, lw=1))
            ax.text(i * cell + cell / 2, y + cell / 2, str(v), ha="center", va="center", fontsize=10)
        by_index: dict[int, list[str]] = {}
        for name, idx in frame.get("pointers", {}).items():
            by_index.setdefault(int(idx), []).append(str(name))
        for idx, names in by_index.items():
            xc = idx * cell + cell / 2
            ax.annotate(
                ",".join(names), xy=(xc, y), xytext=(xc, y - 0.42), ha="center", va="top", fontsize=9,
                color=PALETTE["red"], arrowprops={"arrowstyle": "-|>", "color": PALETTE["red"], "lw": 1},
            )
        ax.text(-0.3, y + cell / 2, frame.get("label", f"step {r + 1}"), ha="right", va="center", fontsize=9, color="#555555")
        if frame.get("note"):
            ax.text(n * cell + 0.3, y + cell / 2, str(frame["note"]), ha="left", va="center", fontsize=9)
    ax.set_xlim(-2.4, n * cell + 4.8)
    ax.set_ylim(-(rows - 1) * gap - 1.0, cell + 0.5)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- table matching
def _records(table: Any) -> list[dict[str, Any]]:
    if hasattr(table, "to_dict"):
        return table.to_dict("records")
    return [dict(r) for r in table]


def _fmt(v: Any) -> str:
    if v is None or (isinstance(v, float) and math.isnan(v)):
        return "NULL"
    if isinstance(v, float) and v.is_integer():
        return str(int(v))  # pandas turns integer columns with NULLs into floats: show 2, not 2.0
    return str(v)


def _col_widths(cols: list[str], rows: list[dict[str, Any]]) -> list[float]:
    """Width of each table column in data units, sized to its longest value or header."""
    widths = []
    for col in cols:
        longest = max([len(str(col))] + [len(_fmt(r.get(col))) for r in rows])
        widths.append(max(1.1, 0.13 * longest + 0.4))
    return widths


def table_match(
    left: Any,
    right: Any,
    left_key: str,
    right_key: str,
    *,
    how: str = "inner",
    left_title: str = "left",
    right_title: str = "right",
    title: str | None = None,
    figsize: tuple[float, float] | None = None,
):
    """Picture of a JOIN: two small tables, lines between rows whose keys match.

    left/right: list of dicts or a pandas DataFrame (keep them small: <= 8 rows, <= 3 columns).
    how: "inner" | "left" | "right" | "full". Matched rows are green; unmatched rows that the
         join keeps (filled with NULLs) are orange; unmatched rows it drops are grey.
    """
    L, R = _records(left), _records(right)
    lcols = list(L[0]) if L else [left_key]
    rcols = list(R[0]) if R else [right_key]
    rh, gap = 0.55, 2.2
    lws, rws = _col_widths(lcols, L), _col_widths(rcols, R)
    lw_, rw_ = sum(lws), sum(rws)
    rx0 = lw_ + gap
    nrows = max(len(L), len(R))
    if figsize is None:
        # same scale on both axes (aspect is equal), so text sized in points always fits its cell
        scale = 0.8
        figsize = (max(5.0, (lw_ + gap + rw_ + 0.6) * scale), max(2.2, (nrows + 5.2) * rh * scale))
    fig, ax = _canvas(figsize, title)
    lmatch = [any(lr.get(left_key) == rr.get(right_key) and lr.get(left_key) is not None for rr in R) for lr in L]
    rmatch = [any(lr.get(left_key) == rr.get(right_key) and rr.get(right_key) is not None for lr in L) for rr in R]
    keep_left = how in ("left", "full")
    keep_right = how in ("right", "full")

    def draw(x0: float, cols: list[str], widths: list[float], rows: list[dict], matched: list[bool], keep: bool, name: str) -> None:
        starts = [x0 + sum(widths[:j]) for j in range(len(cols))]
        ax.text(x0 + sum(widths) / 2, rh * 1.6, name, ha="center", va="bottom", fontsize=10, fontweight="bold")
        for j, col in enumerate(cols):
            ax.add_patch(Rectangle((starts[j], 0), widths[j], rh, fc=FILL["grey"], ec=EDGE, lw=1))
            ax.text(starts[j] + widths[j] / 2, rh / 2, col, ha="center", va="center", fontsize=9, fontweight="bold")
        for i, row in enumerate(rows):
            y = -(i + 1) * rh
            fc = FILL["green"] if matched[i] else (FILL["orange"] if keep else "white")
            colour = "#000000" if (matched[i] or keep) else "#9E9E9E"
            for j, col in enumerate(cols):
                ax.add_patch(Rectangle((starts[j], y), widths[j], rh, fc=fc, ec=EDGE, lw=1))
                ax.text(starts[j] + widths[j] / 2, y + rh / 2, _fmt(row.get(col)), ha="center", va="center", fontsize=9, color=colour)

    draw(0.0, lcols, lws, L, lmatch, keep_left, left_title)
    draw(rx0, rcols, rws, R, rmatch, keep_right, right_title)
    for i, lr in enumerate(L):
        for j, rr in enumerate(R):
            if lr.get(left_key) is not None and lr.get(left_key) == rr.get(right_key):
                y1 = -(i + 1) * rh + rh / 2
                y2 = -(j + 1) * rh + rh / 2
                ax.plot([lw_, rx0], [y1, y2], color=PALETTE["green"], lw=1.6)
    legend = "green = matched    orange = kept with NULLs    grey = dropped"
    ax.text((lw_ + rx0 + rw_) / 2, -(nrows + 1.6) * rh, legend, ha="center", va="top", fontsize=8.5, color="#555555")
    ax.set_xlim(-0.3, rx0 + rw_ + 0.3)
    ax.set_ylim(-(nrows + 2.6) * rh, rh * 2.6)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- memory diagram
def memory_diagram(
    names: Sequence[tuple[str, Any]],
    objects: Mapping[Any, str] | Sequence[tuple[Any, str]],
    *,
    left_title: str = "Names",
    right_title: str = "Objects",
    title: str | None = None,
    figsize: tuple[float, float] | None = None,
):
    """Box-and-arrow picture of names pointing at objects (Python Tutor style).

    names:   sequence of (name, object_id), e.g. [("a", 1), ("b", 1)]
    objects: mapping object_id -> label, e.g. {1: "list  [1, 2, 3]"}
    Also works for stack vs heap: left_title="Stack", right_title="Heap".
    """
    objs = dict(objects)
    order: list[Any] = []
    for _, oid in names:
        if oid not in order and oid in objs:
            order.append(oid)
    order += [oid for oid in objs if oid not in order]
    rows = max(len(names), len(order))
    bh, step = 0.55, 0.85
    name_chars = max((len(str(n)) for n, _ in names), default=0)
    label_chars = max((len(str(v)) for v in objs.values()), default=0)
    y_range = (rows - 1) * step + 1.6
    top = 0.84 if title else 0.97

    def widths(scale: float) -> tuple[float, float]:
        """Box widths (data units) that fit the longest labels at ``scale`` inches per unit.
        A monospace character is ~0.084 in wide at 10 pt and ~0.075 in at 9 pt."""
        return max(1.6, 0.0836 / scale * name_chars + 0.35), max(3.4, 0.0752 / scale * label_chars + 0.45)

    if figsize is None:  # choose the figure so that one data unit is 0.9 inch
        nw, ow = widths(0.9)
        figsize = (max(6.0, (nw + ow + 2.8) * 0.9 / 0.96), y_range * 0.9 / (top - 0.02))
    else:  # a given figure fixes the scale; widen the boxes until the text fits
        scale = 0.9
        for _ in range(5):
            nw, ow = widths(scale)
            scale = min(0.96 * figsize[0] / (nw + ow + 2.8), (top - 0.02) * figsize[1] / y_range)
    nx0, ox0 = 0.0, nw + 2.2
    fig, ax = _canvas(figsize, title)
    fig.subplots_adjust(left=0.02, right=0.98, bottom=0.02, top=top)
    ax.text(nx0 + nw / 2, 0.75, left_title, ha="center", fontsize=10, fontweight="bold")
    ax.text(ox0 + ow / 2, 0.75, right_title, ha="center", fontsize=10, fontweight="bold")
    obj_patch = {}
    for k, oid in enumerate(order):
        y = -k * step
        patch = FancyBboxPatch((ox0, y), ow, bh, boxstyle="round,pad=0.02,rounding_size=0.12", fc=FILL["yellow"], ec=EDGE, lw=1.1)
        ax.add_patch(patch)
        obj_patch[oid] = patch
        ax.text(ox0 + 0.15, y + bh / 2, objs[oid], ha="left", va="center", fontsize=9, family="monospace")
    for k, (name, oid) in enumerate(names):
        y = -k * step
        patch = Rectangle((nx0, y), nw, bh, fc=FILL["blue"], ec=EDGE, lw=1.1)
        ax.add_patch(patch)
        ax.text(nx0 + nw / 2, y + bh / 2, name, ha="center", va="center", fontsize=10, family="monospace")
        if oid in obj_patch:
            target = obj_patch[oid]
            tx, ty = target.get_x(), target.get_y() + bh / 2
            ax.add_patch(
                FancyArrowPatch((nx0 + nw, y + bh / 2), (tx, ty), arrowstyle="-|>", mutation_scale=13, color=PALETTE["blue"], lw=1.3)
            )
    ax.set_xlim(-0.3, ox0 + ow + 0.3)
    ax.set_ylim(-(rows - 1) * step - 0.4, 1.2)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- gantt
def gantt(
    bars: Sequence[Sequence[Any]],
    *,
    title: str | None = None,
    xlabel: str = "time",
    figsize: tuple[float, float] | None = None,
):
    """Horizontal bars over time.

    bars: sequence of (row_label, start, end) or (row_label, start, end, text).
    Rows keep their first-seen order; each row gets its own colour.
    """
    labels: list[str] = []
    for b in bars:
        if b[0] not in labels:
            labels.append(b[0])
    if figsize is None:
        figsize = (8.0, max(1.8, len(labels) * 0.55 + 1.0))
    fig, ax = plt.subplots(figsize=figsize)
    colours = [PALETTE[k] for k in ("blue", "orange", "green", "red", "purple", "sky")]
    for b in bars:
        row = labels.index(b[0])
        start, end = float(b[1]), float(b[2])
        ax.barh(row, end - start, left=start, height=0.6, color=colours[row % len(colours)], edgecolor=EDGE)
        text = b[3] if len(b) > 3 else ""
        if text:
            ax.text(start + (end - start) / 2, row, str(text), ha="center", va="center", fontsize=8, color="white")
    ax.set_yticks(range(len(labels)), labels)
    ax.invert_yaxis()
    ax.set_xlabel(xlabel)
    if title:
        ax.set_title(title)
    ax.grid(axis="y", visible=False)
    return fig, ax


# --------------------------------------------------------------------------- heap diagram
def heap_diagram(
    values: Sequence[Any],
    *,
    highlight: Sequence[int] = (),
    title: str | None = None,
    figsize: tuple[float, float] | None = None,
):
    """Draw an array-backed binary heap as a tree (top) and the underlying list (bottom).

    Children of index i live at 2*i + 1 and 2*i + 2. ``highlight`` indexes are drawn in orange.
    """
    n = len(values)
    depth = max(1, math.floor(math.log2(n)) + 1) if n else 1
    width = 2 ** (depth - 1)
    if figsize is None:
        figsize = (max(6.0, width * 1.1 + 2), 2.0 + depth * 1.1)
    fig, ax = _canvas(figsize, title)
    pos = {}
    for i in range(n):
        level = math.floor(math.log2(i + 1))
        idx_in_level = i - (2**level - 1)
        span = width / 2**level
        pos[i] = ((idx_in_level + 0.5) * span * 1.2, -level * 1.2)
    for i in range(n):
        for c in (2 * i + 1, 2 * i + 2):
            if c < n:
                ax.plot([pos[i][0], pos[c][0]], [pos[i][1], pos[c][1]], color=EDGE, lw=1, zorder=1)
    for i, v in enumerate(values):
        fc = FILL["orange"] if i in highlight else FILL["blue"]
        ax.add_patch(Circle(pos[i], 0.36, fc=fc, ec=EDGE, lw=1.1, zorder=2))
        ax.text(*pos[i], str(v), ha="center", va="center", fontsize=10, zorder=3)
        ax.text(pos[i][0] + 0.42, pos[i][1] + 0.3, f"[{i}]", fontsize=7, color="#777777")
    y0 = -depth * 1.2 - 0.5
    cw = 0.8
    x0 = (width * 1.2 - n * cw) / 2
    for i, v in enumerate(values):
        fc = FILL["orange"] if i in highlight else "white"
        ax.add_patch(Rectangle((x0 + i * cw, y0), cw, cw, fc=fc, ec=EDGE, lw=1))
        ax.text(x0 + i * cw + cw / 2, y0 + cw / 2, str(v), ha="center", va="center", fontsize=10)
        ax.text(x0 + i * cw + cw / 2, y0 - 0.12, str(i), ha="center", va="top", fontsize=7, color="#777777")
    ax.text(x0 - 0.2, y0 + cw / 2, "list:", ha="right", va="center", fontsize=9, color="#555555")
    ax.set_xlim(min(x0, 0) - 1.2, max(width * 1.2, x0 + n * cw) + 0.6)
    ax.set_ylim(y0 - 0.6, 0.8)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- graph
def graph(
    edges: Sequence[Sequence[Any]],
    *,
    directed: bool = False,
    pos: Mapping[Any, tuple[float, float]] | None = None,
    highlight_nodes: Sequence[Any] = (),
    highlight_edges: Sequence[tuple[Any, Any]] = (),
    title: str | None = None,
    figsize: tuple[float, float] = (6, 4),
    seed: int = 7,
):
    """Draw a small graph. Edges are (u, v) or (u, v, weight); weights are shown on the edges."""
    import networkx as nx

    G = nx.DiGraph() if directed else nx.Graph()
    weighted = False
    for e in edges:
        if len(e) > 2:
            G.add_edge(e[0], e[1], weight=e[2])
            weighted = True
        else:
            G.add_edge(e[0], e[1])
    layout = dict(pos) if pos is not None else nx.spring_layout(G, seed=seed)
    fig, ax = _canvas(figsize, title)
    hl_edges = {tuple(e) for e in highlight_edges} | ({(v, u) for u, v in highlight_edges} if not directed else set())
    normal = [e for e in G.edges() if e not in hl_edges]
    special = [e for e in G.edges() if e in hl_edges]
    kw = {"arrows": directed, "arrowsize": 14} if directed else {}
    nx.draw_networkx_edges(G, layout, edgelist=normal, ax=ax, edge_color="#888888", width=1.4, **kw)
    nx.draw_networkx_edges(G, layout, edgelist=special, ax=ax, edge_color=PALETTE["red"], width=3, **kw)
    colours = [FILL["orange"] if n in highlight_nodes else FILL["blue"] for n in G.nodes()]
    nx.draw_networkx_nodes(G, layout, ax=ax, node_color=colours, edgecolors=EDGE, node_size=650)
    nx.draw_networkx_labels(G, layout, ax=ax, font_size=10)
    if weighted:
        nx.draw_networkx_edge_labels(G, layout, edge_labels=nx.get_edge_attributes(G, "weight"), ax=ax, font_size=8)
    return fig, ax


# --------------------------------------------------------------------------- trees
def _tree_from_level_order(values: Sequence[Any]):
    """LeetCode level order ([3, 9, 20, None, None, 15, 7]) → {id: (label, left_id, right_id)}."""
    if not values or values[0] is None:
        return {}, None
    nodes: dict[int, list[Any]] = {0: [values[0], None, None]}
    queue, i, next_id = [0], 1, 1
    while queue and i < len(values):
        parent = queue.pop(0)
        for side in (1, 2):
            if i < len(values) and values[i] is not None:
                nodes[next_id] = [values[i], None, None]
                nodes[parent][side] = next_id
                queue.append(next_id)
                next_id += 1
            i += 1
    return nodes, 0


def _tree_node_w(text: str) -> float:
    """Width of a tree node in data units: a circle for short labels, else a box sized to the text."""
    return 0.68 if len(text) <= 3 else 0.13 * len(text) + 0.3


def tree(
    root: Any,
    *,
    highlight: Sequence[Any] = (),
    dim: Sequence[Any] = (),
    title: str | None = None,
    figsize: tuple[float, float] | None = None,
):
    """Draw a rooted tree: a binary tree in LeetCode level order, or a nested recursion tree.

    ``root`` is either
        a list in LeetCode level order, ``[3, 9, 20, None, None, 15, 7]`` — a binary tree; a lone
            child is drawn on its own side (x = in-order position), or
        a nested node ``(label, [child, ...])`` where a child is another node or a bare label
            (a leaf) — any tree, e.g. the calls of ``fib(4)``.
    Nodes whose label is in ``highlight`` are orange; nodes in ``dim`` are grey (pruned branches,
    memo hits). Labels are compared as strings, so ``highlight=[20]`` and ``["20"]`` both work.
    Siblings get the width their own subtrees need. If ``figsize`` is smaller than the natural
    size (or a wide tree hits the 16-inch cap), the text shrinks with the drawing.
    """
    hl, dm = {str(x) for x in highlight}, {str(x) for x in dim}
    labels: dict[int, str] = {}
    kids: dict[int, list[int]] = {}
    pos: dict[int, tuple[float, float]] = {}
    if isinstance(root, list):
        nodes, top = _tree_from_level_order(root)
        order = iter(range(len(nodes)))

        def place(nid: int | None, depth: int) -> None:
            if nid is None:
                return
            label, left, right = nodes[nid]
            place(left, depth + 1)
            labels[nid] = str(label)
            kids[nid] = [c for c in (left, right) if c is not None]
            pos[nid] = (float(next(order)), -float(depth))
            place(right, depth + 1)

        place(top, 0)
    else:
        counter = iter(range(10**6))

        def build(node: Any, depth: int) -> int:
            nid = next(counter)
            label, children = node if isinstance(node, tuple) else (node, [])
            labels[nid] = str(label)
            kids[nid] = [build(c, depth + 1) for c in children]
            pos[nid] = (0.0, -float(depth))
            return nid

        top = build(root, 0)
        gap = 0.3
        span: dict[int, float] = {}

        def need(nid: int) -> float:  # width a subtree needs: its own box or its children side by side
            span[nid] = max(_tree_node_w(labels[nid]), sum(need(c) for c in kids[nid]) + gap * max(0, len(kids[nid]) - 1))
            return span[nid]

        def lay(nid: int, left: float) -> None:
            children = kids[nid]
            inner = sum(span[c] for c in children) + gap * max(0, len(children) - 1)
            x = left + (span[nid] - inner) / 2
            for c in children:
                lay(c, x)
                x += span[c] + gap
            cx = (pos[children[0]][0] + pos[children[-1]][0]) / 2 if children else left + span[nid] / 2
            pos[nid] = (cx, pos[nid][1])

        need(top)
        lay(top, 0.0)
    if not pos:
        fig, ax = _canvas(figsize or (4, 1.5), title)
        ax.text(0.5, 0.5, "(empty tree)", ha="center", va="center", transform=ax.transAxes)
        return fig, ax
    if isinstance(root, list):  # in-order columns: one column per node, as wide as the widest box
        sx = max(1.0, max(_tree_node_w(t) for t in labels.values()) + 0.3)
        pos = {k: (x * sx, y) for k, (x, y) in pos.items()}
    sy = 1.1
    pos = {k: (x, y * sy) for k, (x, y) in pos.items()}
    x_lo = min(pos[k][0] - _tree_node_w(t) / 2 for k, t in labels.items()) - 0.3
    x_hi = max(pos[k][0] + _tree_node_w(t) / 2 for k, t in labels.items()) + 0.3
    ys = [p[1] for p in pos.values()]
    y_lo, y_hi = min(ys) - 0.6, max(ys) + 0.6
    if figsize is None:
        figsize = (min(16.0, max(4.0, (x_hi - x_lo) * 0.75 + 1)), max(2.0, (y_hi - y_lo) * 0.75 + 0.8))
    # 0.75 in per unit is the natural scale; shrink the text with the drawing if the figure is smaller
    scale = min(1.0, (figsize[0] - 1) / ((x_hi - x_lo) * 0.75), (figsize[1] - 0.8) / ((y_hi - y_lo) * 0.75))
    font = 9 * max(0.45, scale)
    fig, ax = _canvas(figsize, title)
    for nid, children in kids.items():
        for c in children:
            ax.plot([pos[nid][0], pos[c][0]], [pos[nid][1], pos[c][1]], color=EDGE, lw=1, zorder=1)
    for nid, text in labels.items():
        fc = FILL["orange"] if text in hl else FILL["grey"] if text in dm else FILL["blue"]
        tc = "#888888" if text in dm and text not in hl else "black"
        if len(text) <= 3:
            ax.add_patch(Circle(pos[nid], 0.34, fc=fc, ec=EDGE, lw=1.1, zorder=2))
        else:
            w = _tree_node_w(text)
            x, y = pos[nid]
            ax.add_patch(FancyBboxPatch((x - w / 2, y - 0.28), w, 0.56, boxstyle="round,pad=0.02,rounding_size=0.12",
                                        fc=fc, ec=EDGE, lw=1.1, zorder=2))
        ax.text(*pos[nid], text, ha="center", va="center", fontsize=font, color=tc, zorder=3)
    ax.set_xlim(x_lo, x_hi)
    ax.set_ylim(y_lo, y_hi)
    ax.set_aspect("equal")
    return fig, ax
    widest = max(len(t) for t in labels.values())
    sx = max(1.0, 0.16 * widest + 0.5)  # horizontal spacing grows with the longest label
    sy = 1.1
    pos = {k: (x * sx, y * sy) for k, (x, y) in pos.items()}
    xs, ys = [p[0] for p in pos.values()], [p[1] for p in pos.values()]
    if figsize is None:
        figsize = (min(16.0, max(4.0, (max(xs) - min(xs)) * 0.75 + 2)), max(2.0, (max(ys) - min(ys)) * 0.75 + 1.6))
    fig, ax = _canvas(figsize, title)
    for nid, children in kids.items():
        for c in children:
            ax.plot([pos[nid][0], pos[c][0]], [pos[nid][1], pos[c][1]], color=EDGE, lw=1, zorder=1)
    for nid, text in labels.items():
        fc = FILL["orange"] if text in hl else FILL["grey"] if text in dm else FILL["blue"]
        tc = "#888888" if text in dm and text not in hl else "black"
        if len(text) <= 3:
            ax.add_patch(Circle(pos[nid], 0.34, fc=fc, ec=EDGE, lw=1.1, zorder=2))
        else:
            w = 0.13 * len(text) + 0.3
            x, y = pos[nid]
            ax.add_patch(FancyBboxPatch((x - w / 2, y - 0.28), w, 0.56, boxstyle="round,pad=0.02,rounding_size=0.12",
                                        fc=fc, ec=EDGE, lw=1.1, zorder=2))
        ax.text(*pos[nid], text, ha="center", va="center", fontsize=9, color=tc, zorder=3)
    pad = 0.13 * widest / 2 + 0.6
    ax.set_xlim(min(xs) - pad, max(xs) + pad)
    ax.set_ylim(min(ys) - 0.6, max(ys) + 0.6)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- DP tables
def dp_table(
    grid: Sequence[Any],
    *,
    row_labels: Sequence[Any] | None = None,
    col_labels: Sequence[Any] | None = None,
    highlight: Sequence[tuple[int, int]] = (),
    reads: Sequence[tuple[int, int]] = (),
    path: Sequence[tuple[int, int]] = (),
    title: str | None = None,
    figsize: tuple[float, float] | None = None,
):
    """Draw a dynamic-programming table (2-D list, or a 1-D list drawn as one row).

    ``None`` cells are drawn empty (not computed yet). Cells are ``(row, col)``:
        ``highlight`` orange — the cell being filled,
        ``reads``     blue, with an arrow into each highlighted cell — the cells its formula uses,
        ``path``      green — a traceback path (e.g. the LCS or the edit script).
    """
    rows = [list(r) for r in grid] if grid and isinstance(grid[0], (list, tuple)) else [list(grid)]
    n_r, n_c = len(rows), max((len(r) for r in rows), default=0)
    cell = 0.8
    if figsize is None:
        figsize = (max(4.0, n_c * cell * 0.9 + 2.2), max(1.6, n_r * cell * 0.9 + 1.4))
    fig, ax = _canvas(figsize, title)
    hl, rd, pt = set(map(tuple, highlight)), set(map(tuple, reads)), set(map(tuple, path))

    def centre(r: int, c: int) -> tuple[float, float]:
        return c * cell + cell / 2, -r * cell + cell / 2

    for r, row in enumerate(rows):
        for c, v in enumerate(row):
            fc = (FILL["orange"] if (r, c) in hl else FILL["blue"] if (r, c) in rd
                  else FILL["green"] if (r, c) in pt else "white")
            ax.add_patch(Rectangle((c * cell, -r * cell), cell, cell, fc=fc, ec=EDGE, lw=1))
            if v is not None:
                text = "∞" if v == math.inf else "-∞" if v == -math.inf else _fmt(v)
                ax.text(*centre(r, c), text, ha="center", va="center", fontsize=9)
    for c, lab in enumerate(col_labels or []):
        ax.text(c * cell + cell / 2, cell + 0.12, str(lab), ha="center", va="bottom", fontsize=9, color="#555555")
    for r, lab in enumerate(row_labels or []):
        ax.text(-0.15, -r * cell + cell / 2, str(lab), ha="right", va="center", fontsize=9, color="#555555")
    for src in rd:
        for dst in hl:
            # an arrow along a row or column that skips cells would cross their numbers: bend it
            skips = (src[0] == dst[0] and abs(src[1] - dst[1]) > 1) or (src[1] == dst[1] and abs(src[0] - dst[0]) > 1)
            ax.add_patch(FancyArrowPatch(centre(*src), centre(*dst), arrowstyle="-|>", mutation_scale=10,
                                         connectionstyle=f"arc3,rad={-0.45 if skips else 0}",
                                         color=PALETTE["blue"], lw=1.2, shrinkA=9, shrinkB=9, zorder=4))
    ax.set_xlim(-1.0, n_c * cell + 0.3)
    ax.set_ylim(-(n_r - 1) * cell - 0.3, cell + 0.6)
    ax.set_aspect("equal")
    return fig, ax


# --------------------------------------------------------------------------- class diagram
_CHAR_W, _LINE_H = 0.079, 0.165  # inches per character (rounded up at 90 dpi) and per line, 8.5 pt monospace


def _class_box(name: str, spec: Mapping[str, Any]) -> dict[str, Any]:
    """Text and size (in inches) of one class box; ``xy`` is the middle of its top edge."""
    kind = spec.get("kind", "class")
    head = ([f"«{kind}»"] if kind != "class" else []) + [name]
    fields, methods = list(spec.get("fields", ())), list(spec.get("methods", ()))
    longest = max(len(line) for line in head + fields + methods)
    w = max(1.1, longest * _CHAR_W + 0.2)
    h = sum(len(part) * _LINE_H + 0.1 for part in (head, fields, methods) if part)
    x, top = spec["xy"]
    return {"head": head, "fields": fields, "methods": methods, "kind": kind, "color": spec.get("color"),
            "left": x - w / 2, "right": x + w / 2, "top": top, "bottom": top - h, "x": x, "y": top - h / 2}


def class_diagram(
    classes: Mapping[str, Mapping[str, Any]],
    relations: Sequence[Sequence[str]] = (),
    *,
    title: str | None = None,
):
    """Draw a small UML class diagram. One unit is one inch, and the boxes size themselves to their text.

    classes:   ``{"ParkingLot": {"xy": (x, y), "kind": "class" | "abstract" | "interface" | "enum",
               "fields": ["floors: list[Floor]"], "methods": ["park(v) -> Ticket"], "color": "#hex"}}``
               ``xy`` is the **middle of the top edge**. Leave about 0.8 between boxes for the lines.
    relations: ``[(src, dst, kind), (src, dst, kind, "label")]`` with the kinds
               ``"inherits"``    src is a subclass of dst: solid line, hollow triangle at dst,
               ``"implements"``  src fulfils the interface dst: dashed line, hollow triangle at dst,
               ``"owns"``        src is made of dst (composition): filled diamond at src,
               ``"has"``         src keeps a reference to dst: open arrow at dst,
               ``"uses"``        src only calls dst: dashed line, open arrow at dst.
    """
    boxes = {name: _class_box(name, spec) for name, spec in classes.items()}
    kinds = {"inherits", "implements", "owns", "has", "uses"}
    links: list[dict[str, Any]] = []
    for rel in relations:
        src, dst, kind = rel[:3]
        if kind not in kinds:
            raise ValueError(f"unknown relation {kind!r}: use one of {sorted(kinds)}")
        a, b = boxes[src], boxes[dst]
        if a["bottom"] >= b["top"] or b["bottom"] >= a["top"]:  # one above the other
            sides = ("bottom", "top") if a["bottom"] >= b["top"] else ("top", "bottom")
        else:
            sides = ("right", "left") if a["x"] <= b["x"] else ("left", "right")
        links.append({"src": src, "dst": dst, "kind": kind, "label": rel[3] if len(rel) > 3 else None, "sides": sides})

    # Spread the line ends along each side of a box; arrows of the same hierarchy share one end.
    ports: dict[tuple[str, str], dict[Any, float]] = {}
    for i, k in enumerate(links):
        for own, other, side in ((k["src"], k["dst"], k["sides"][0]), (k["dst"], k["src"], k["sides"][1])):
            tree = own == k["dst"] and k["kind"] in ("inherits", "implements")
            axis = "x" if side in ("top", "bottom") else "y"
            key = k["kind"] if tree else i
            k["port_src" if own == k["src"] else "port_dst"] = (own, side, key)
            group = ports.setdefault((own, side), {})
            group[key] = boxes[own][axis] if tree else boxes[other][axis]

    def end(port: tuple[str, str, Any]) -> tuple[float, float]:
        own, side, key = port
        box, order = boxes[own], sorted(ports[own, side], key=lambda q: (ports[own, side][q], str(q)))
        share = (order.index(key) + 1) / (len(order) + 1)
        if side in ("top", "bottom"):
            return box["left"] + share * (box["right"] - box["left"]), box[side]
        return box[side], box["bottom"] + share * (box["top"] - box["bottom"])

    lo_x, hi_x = min(b["left"] for b in boxes.values()) - 0.3, max(b["right"] for b in boxes.values()) + 0.3
    lo_y, hi_y = min(b["bottom"] for b in boxes.values()) - 0.2, max(b["top"] for b in boxes.values()) + 0.2
    fig = plt.figure(figsize=(hi_x - lo_x, hi_y - lo_y + (0.4 if title else 0)))
    ax = fig.add_axes([0, 0, 1, (hi_y - lo_y) / fig.get_figheight()])
    ax.set_axis_off()
    if title:
        ax.set_title(title)

    fills = {"class": FILL["blue"], "abstract": FILL["yellow"], "interface": FILL["green"], "enum": FILL["grey"]}
    for box in boxes.values():
        ax.add_patch(Rectangle((box["left"], box["bottom"]), box["right"] - box["left"], box["top"] - box["bottom"],
                               fc="white", ec=EDGE, lw=1.2, zorder=3))
        y = box["top"]
        for part in ("head", "fields", "methods"):
            lines = box[part]
            if not lines:
                continue
            h = len(lines) * _LINE_H + 0.1
            if part == "head":
                ax.add_patch(Rectangle((box["left"], y - h), box["right"] - box["left"], h, ec=EDGE, lw=1.2, zorder=4,
                                       fc=box["color"] or fills.get(box["kind"], FILL["blue"])))
            else:
                ax.plot([box["left"], box["right"]], [y, y], color=EDGE, lw=0.8, zorder=5)
            for n, line in enumerate(lines):
                centred = part == "head"
                ax.text(box["x"] if centred else box["left"] + 0.1, y - 0.05 - (n + 0.5) * _LINE_H, line,
                        ha="center" if centred else "left", va="center", fontsize=8.5, family="monospace", zorder=6,
                        weight="bold" if centred and line == lines[-1] else "normal",
                        style="italic" if centred and line.startswith("«") else "normal")
            y -= h

    out = {"top": (0, 1), "bottom": (0, -1), "left": (-1, 0), "right": (1, 0)}

    def marker(at: tuple[float, float], side: str, length: float, half: float, *, diamond: bool, fill: str):
        """A triangle or diamond whose tip touches the box at ``at``; returns where the line starts."""
        dx, dy = out[side]
        mid = (at[0] + dx * length / (2 if diamond else 1), at[1] + dy * length / (2 if diamond else 1))
        far = (at[0] + dx * length, at[1] + dy * length)
        points = [at, (mid[0] - dy * half, mid[1] + dx * half), far, (mid[0] + dy * half, mid[1] - dx * half)]
        ax.add_patch(Polygon(points if diamond else [points[0], points[1], points[3]], closed=True,
                             fc=fill, ec=EDGE, lw=1.1, zorder=5))
        return far

    for k in links:
        p, q = end(k["port_src"]), end(k["port_dst"])
        dashed = k["kind"] in ("implements", "uses")
        if k["kind"] == "owns":
            p = marker(p, k["sides"][0], 0.22, 0.07, diamond=True, fill=EDGE)
        if k["kind"] in ("inherits", "implements"):
            q = marker(q, k["sides"][1], 0.15, 0.09, diamond=False, fill="white")
        if k["sides"][0] in ("top", "bottom"):  # right-angled route through the middle
            m = (p[1] + q[1]) / 2
            route = [p, (p[0], m), (q[0], m), q]
        else:
            m = (p[0] + q[0]) / 2
            route = [p, (m, p[1]), (m, q[1]), q]
        ax.plot(*zip(*route), color=EDGE, lw=1.1, ls="--" if dashed else "-", zorder=2)
        if k["kind"] in ("owns", "has", "uses"):  # open arrow head, two strokes
            dx, dy = out[k["sides"][1]]
            for s in (-1, 1):
                ax.plot([q[0], q[0] + dx * 0.13 - s * dy * 0.07], [q[1], q[1] + dy * 0.13 + s * dx * 0.07],
                        color=EDGE, lw=1.1, zorder=5)
        if k["label"]:
            (x1, y1), (x2, y2) = route[1], route[2]
            ax.text((x1 + x2) / 2, (y1 + y2) / 2, k["label"], fontsize=8, color=PALETTE["red"], ha="center", va="center",
                    zorder=7, bbox={"fc": "white", "ec": "none", "pad": 1.2})
    ax.set_xlim(lo_x, hi_x)
    ax.set_ylim(lo_y, hi_y)
    ax.set_aspect("equal")
    return fig, ax
