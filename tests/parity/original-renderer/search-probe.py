"""Render the four built-in search engines from the pinned FlyEnv checkout on macOS."""
import argparse
import importlib.util
import json
import re
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent


def plugin_service(root, original, commit):
    """Mount the pinned plugin's version table. Its other tabs have their own probe."""
    target = root / "src/render/components/OpenSearch"
    target.mkdir()
    for name in ("Index.vue", "aside.vue", "opensearch.svg"):
        source = commit + ":plugins/opensearch/render/" + name
        (target / name).write_bytes(subprocess.check_output(["git", "-C", original, "show", source]))
    for name in ("Config.vue", "Logs.vue"):
        (target / name).write_text("<template><div /></template>")
    (target / "lang.ts").write_text("export const OpenSearchT = key => key")
    (target / "DashboardsPanel.ts").write_text(
        "export default { opening: false, open() { throw Error('Outside service table probe') } }")


def capture(destination, full, overlays=False, issue_id="79d7hscn"):
    if not re.fullmatch("[a-z0-9_]{8}", issue_id):
        raise ValueError("Expected the 8-character temporary directory suffix printed by verify-search-issues.py")
    spec = importlib.util.spec_from_file_location("composer", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with TemporaryDirectory(prefix="flyenv-search-renderer-") as directory:
        base = Path(directory)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html", "service-adapters.mjs",
                     "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for part in ("page.mjs", "adapters.mjs", "boundaries.mjs"):
            (base / ("composer-" + part)).symlink_to(HERE / ("search-" + part))
        (base / "composer-captures.cjs").symlink_to(
            HERE / ("search-overlays.cjs" if overlays else "search-captures.cjs"))
        # Use the same paths as the native run. Their width affects line wrapping.
        profiles = (HERE / "search-profiles.mjs").read_text()
        (base / "bun-deno-profiles.mjs").write_text("const issueId = " + json.dumps(issue_id) + "\n" + profiles)
        renderer = (HERE / "service-renderer.mjs").read_text()
        anchor = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" })'
        assert renderer.count(anchor) == 1
        (base / "service-renderer.mjs").write_text(
            'import { SelectedAside } from "@proof/service-page"\n' +
            renderer.replace(anchor, 'h(SelectedAside, { compact })'))
        composer.RESOURCES = base
        composer.capture(HERE.parents[3] / "FlyEnv", destination.resolve(), capture_mode="full" if full else "quick",
                         prepare=plugin_service if overlays else None)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--full", action="store_true")
    mode.add_argument("--overlays", action="store_true", help="Capture sidebar hints and real version error templates")
    parser.add_argument("--issue-id", default="79d7hscn", help="Use the temporary directory suffix from the NSH error run")
    args = parser.parse_args()
    capture(args.screenshots_dir, args.full, args.overlays, args.issue_id)
