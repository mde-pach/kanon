"""Runs the shared features in ``compatibility/features`` against the Python package."""

from pathlib import Path

from pytest_bdd import scenarios

FEATURES = Path(__file__).resolve().parents[3] / "compatibility" / "features"

scenarios(*sorted(str(path) for path in FEATURES.glob("*.feature") if not path.stem.endswith("-typescript")))
