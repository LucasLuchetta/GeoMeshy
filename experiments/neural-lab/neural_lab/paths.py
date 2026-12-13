"""Persistent locations. Weights and third-party sources never live in Git."""

import os
from pathlib import Path

LAB_ROOT = Path(__file__).resolve().parents[1]


def home() -> Path:
    """Persistent cache: GEOMESHY_NEURAL_HOME or %LOCALAPPDATA%/GeoMeshy/neural-lab."""
    env = os.environ.get("GEOMESHY_NEURAL_HOME")
    if env:
        base = Path(env)
    else:
        base = Path(os.environ.get("LOCALAPPDATA", Path.home() / ".cache")) / "GeoMeshy" / "neural-lab"
    base.mkdir(parents=True, exist_ok=True)
    return base


def triposr_src() -> Path:
    return home() / "src" / "TripoSR"


def triposr_weights() -> Path:
    return home() / "weights" / "triposr"


def hf_cache() -> Path:
    return home() / "hf"


def runs_dir() -> Path:
    d = LAB_ROOT / "outputs"
    d.mkdir(parents=True, exist_ok=True)
    return d
