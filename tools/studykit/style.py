"""Consistent, colour-blind-safe matplotlib styling for lessons.

Usage (first code cell of a lesson):

    from studykit import style
    style.use()
"""

from __future__ import annotations

import warnings
from pathlib import Path

import matplotlib as mpl
import matplotlib.pyplot as plt  # noqa: F401  (importing pyplot first lets our rcParams win over backend defaults)

# Okabe–Ito palette: distinguishable with the common forms of colour blindness.
PALETTE: dict[str, str] = {
    "blue": "#0072B2",
    "orange": "#E69F00",
    "green": "#009E73",
    "red": "#D55E00",
    "purple": "#CC79A7",
    "sky": "#56B4E9",
    "yellow": "#F0E442",
    "black": "#000000",
    "grey": "#7F7F7F",
}

CYCLE: list[str] = [PALETTE[k] for k in ("blue", "orange", "green", "red", "purple", "sky", "yellow", "black")]

# Soft fills for diagram boxes (light enough for black text).
FILL: dict[str, str] = {
    "blue": "#E6F0FA",
    "green": "#E3F2E1",
    "yellow": "#FFF4D6",
    "orange": "#FDE3C8",
    "red": "#F9D7D3",
    "grey": "#EEEEEE",
    "window": "#CFE8FF",
}


def _short_warning(message, category, filename, lineno, line=None) -> str:  # noqa: ANN001 - warnings API
    """Format a warning with the file name only: an absolute path would reveal the author's machine."""
    return f"{Path(filename).name}:{lineno}: {category.__name__}: {message}\n"


def use(dpi: int = 90) -> None:
    """Apply the lesson plot style. Call once near the top of a notebook.

    White backgrounds are forced so plots stay readable in dark editor themes. Warnings printed
    afterwards show the file name instead of the full path (saved outputs must not leak local paths).
    """
    warnings.formatwarning = _short_warning
    mpl.rcParams.update(
        {
            "figure.figsize": (7, 4),
            "figure.dpi": dpi,
            "savefig.dpi": dpi,
            "figure.facecolor": "white",
            "savefig.facecolor": "white",
            "axes.facecolor": "white",
            "axes.prop_cycle": mpl.cycler(color=CYCLE),
            "axes.grid": True,
            "grid.alpha": 0.3,
            "axes.spines.top": False,
            "axes.spines.right": False,
            "axes.titlesize": 12,
            "axes.titleweight": "bold",
            "axes.labelsize": 11,
            "legend.frameon": False,
            "font.size": 10,
        }
    )
