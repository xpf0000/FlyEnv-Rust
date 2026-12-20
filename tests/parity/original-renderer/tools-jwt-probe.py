"""Capture JWT using the same pinned Tools renderer and isolated profile as RSA."""
from importlib import import_module
from pathlib import Path

if __name__ == "__main__":
    original = Path(__file__).resolve().parents[4] / "FlyEnv"
    output = Path("docs/v1/evidence/macos/jwt-encoder-decoder/original")
    import_module("tools-rsa-probe").capture(original.resolve(), output.resolve(), tool="jwt")
