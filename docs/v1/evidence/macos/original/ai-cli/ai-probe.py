"""Capture pinned FlyEnv AI CLI Vue views using the repository's isolated Electron probe."""
import argparse
import hashlib
import importlib.util
from pathlib import Path
import shutil
import struct
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--original-checkout", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's installed Electron dependencies")

    repo = args.repo.resolve()
    original = (args.original_checkout or repo.parent / "FlyEnv").resolve()
    resources = repo / "tests/parity/original-renderer"
    output = args.screenshots_dir.resolve()
    output.parent.mkdir(parents=True,exist_ok=True)
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(composer)
    real_temp = tempfile.TemporaryDirectory
    composer.tempfile = type("Staging", (), {"TemporaryDirectory": lambda dir, prefix: real_temp(dir=output.parent, prefix=prefix)})
    with real_temp(dir=output.parent, prefix="flyenv-ai-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "composer-boundaries.mjs").symlink_to(HERE / "ai-boundaries.mjs")
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"ai-{suffix}")
        aside = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }),'
        replacement = '''h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }, () => [
    h("div", { class: "aside-inner" }, [h("ul", { class: "menu top-menu" }, [__AI_ASIDE__])]),
  ]),'''
        renderer = (resources / "service-renderer.mjs").read_text()
        assert renderer.count(aside) == 1
        modules = ["Kimi","ClaudeCode","Codex","OpenCode","Antigravity","CopilotCli"]
        renderer = "".join(f'import {m}Aside from "./src/render/components/{m}/aside.vue"\n' for m in modules) + renderer
        replacement = replacement.replace("__AI_ASIDE__", ", ".join(f"h({m}Aside)" for m in modules))
        renderer = renderer.replace(aside, replacement)
        renderer = renderer.replace('document.documentElement.className = "light"\ndocument.documentElement.lang = "en"\nconst query = new URLSearchParams(location.search)', 'const query = new URLSearchParams(location.search)\ndocument.documentElement.className = query.get("theme") ?? "light"\ndocument.documentElement.lang = query.get("lang") ?? "en"')
        renderer = 'import { createPinia } from "pinia"\nimport { I18nT } from "./bun-deno-adapters.mjs"\n' + renderer
        renderer = renderer.replace("  app.use(ElementPlus)", "  app.use(createPinia())\n  app.config.globalProperties.$t = I18nT\n  app.use(ElementPlus)")
        (base / "service-renderer.mjs").write_text(renderer)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "ai", rows: [], path: [], brew: [], port: [] }\n'
            'export const fixtureRoot = "/private/tmp/flyenv-ai-preview"\n'
        )

        (base / "host.cjs").unlink()
        host = (resources / "host.cjs").read_text().replace('console.error("renderer", d.message)', 'console.log("renderer", d.message)')
        (base / "host.cjs").write_text(host)
        composer.RESOURCES = base
        captured = base / "shots"
        composer.capture(original, captured, capture_module="ai")
        output.mkdir(parents=True, exist_ok=True)
        log = (captured / "composer-renderer.log").read_text().splitlines()
        assert not any("renderer " in line and "Error:" in line for line in log)
        layout = [line.removeprefix("AI_LAYOUT ") for line in log
                  if line.startswith("AI_LAYOUT ")]
        receipts = [line for line in log if line.startswith("AI_PASS ")]
        shots = sorted(captured.glob("original-*.png"))
        assert len(layout) == len(shots) == 106 and len(receipts) == 12, receipts
        (output / "layout.jsonl").write_text("\n".join(layout) + "\n")
        (output / "renderer.log").write_text("\n".join(receipts) + "\n")
        hashes = []
        for shot in shots:
            data = shot.read_bytes()
            expected = (2400, 1600) if "-en-" in shot.name else (1800, 1600)
            assert data.startswith(b"\x89PNG\r\n\x1a\n") and struct.unpack(">II", data[16:24]) == expected
            hashes.append(hashlib.sha256(data).hexdigest() + "  " + shot.name)
            shutil.copyfile(shot, output / shot.name)
        (output / "sha256.txt").write_text("\n".join(hashes) + "\n")


if __name__ == "__main__":
    main()
