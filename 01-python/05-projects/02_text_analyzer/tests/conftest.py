"""Make the project folder importable, so that the tests can ``import text_analyzer``.

pytest puts the ``tests`` folder on ``sys.path``; the module under test lives one level up.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
