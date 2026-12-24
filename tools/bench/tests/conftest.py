"""The tool's folder on the import path (its modules are plain scripts next to each other)."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
