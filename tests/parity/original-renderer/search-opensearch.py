"""Run the pinned plugin renderer at the narrow and wide window sizes used by the search suite."""
import argparse
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory

PARITY = Path(__file__).resolve().parents[1]
ORIGINAL = PARITY.parents[1] / "docs/v1/evidence/macos/original/opensearch-plugin"


def capture(out):
    spec = importlib.util.spec_from_file_location("opensearch_renderer", ORIGINAL / "probe.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    with TemporaryDirectory(prefix="flyenv-opensearch-sizes-") as tmp:
        base = Path(tmp)
        for component in ("renderer.mjs", "adapters.mjs", "brew.mjs", "vite.mjs"):
            (base / component).symlink_to(ORIGINAL / component)
        # Keep the Vue application and adapters untouched. Only the offscreen
        # Electron window and the corresponding viewport assertions change.
        (base / "original-renderer").symlink_to(PARITY / "original-renderer", target_is_directory=True)
        host = Path("ai-memory-window/host.cjs")
        (base / host).parent.mkdir()
        session = (PARITY / host).read_text().replace('["en", "light", 1200]', '["zh", "light", 1480]')
        session = session.replace('["zh", "dark", 900]', '["zh", "dark", 800]')
        session = session.replace("height: 800,", "height: width === 800 ? 600 : 800,")
        (base / host).write_text(session)
        capture = (ORIGINAL / "captures.cjs").read_text()
        capture = capture.replace("[width, 800]", "[width, width === 800 ? 600 : 800]")
        capture = capture.replace("png.readUInt32BE(20), 800", "png.readUInt32BE(20), width === 800 ? 600 : 800")
        (base / "captures.cjs").write_text(capture)
        module.HOST = module.HERE = base
        module.capture(module.REPO.parent / "FlyEnv", out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    capture(parser.parse_args().screenshots_dir.resolve())
