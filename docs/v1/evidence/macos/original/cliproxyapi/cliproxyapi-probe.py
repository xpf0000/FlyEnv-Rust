"""Capture pinned FlyEnv cliproxyapi Vue views using the repository's isolated Electron probe."""
import argparse
import hashlib
import subprocess
import json
import io
import tarfile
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
    with real_temp(dir=output.parent, prefix="flyenv-cliproxyapi-capture-") as staging:
        base = Path(staging)
        for name in ("host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "composer-boundaries.mjs").symlink_to(HERE / "cliproxyapi-boundaries.mjs")
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"cliproxyapi-{suffix}")
        aside = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }),'
        replacement = '''h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }, () => [
    h("div", { class: "aside-inner" }, [h("ul", { class: "menu top-menu" }, [h(CliProxyAPIAside)])]),
  ]),'''
        renderer = (resources / "service-renderer.mjs").read_text()
        assert renderer.count(aside) == 1
        renderer = 'import CliProxyAPIAside from "./src/render/components/CliProxyAPI/aside.vue"\n' + renderer
        renderer = renderer.replace(aside, replacement)
        renderer = renderer.replace('document.documentElement.className = "light"\ndocument.documentElement.lang = "en"\nconst query = new URLSearchParams(location.search)', 'const query = new URLSearchParams(location.search)\ndocument.documentElement.className = query.get("theme") ?? "light"\ndocument.documentElement.lang = query.get("lang") ?? "en"')
        renderer = 'import { createPinia } from "pinia"\nimport { I18nT } from "./bun-deno-adapters.mjs"\n' + renderer
        renderer = renderer.replace("  app.use(ElementPlus)", "  app.use(createPinia())\n  app.config.globalProperties.$t = I18nT\n  app.use(ElementPlus)")
        (base / "service-renderer.mjs").write_text(renderer)
        sources = subprocess.check_output(["git","-C",original,"archive",composer.PIN,
            "static/tmpl/cliproxyapi.yaml","static/tmpl/cliproxyapi.zh.yaml","src/fork/module/CliProxyAPI/index.ts"])
        with tarfile.open(fileobj=io.BytesIO(sources)) as archive:
            templates = {lang: archive.extractfile("static/tmpl/cliproxyapi"+ext+".yaml").read().decode()
                         for lang,ext in (("en",""),("zh",".zh"))}
            templates["env"] = archive.extractfile("src/fork/module/CliProxyAPI/index.ts").read().decode().split("const envContent = `")[1].split("`")[0]
        (base / "bun-deno-profiles.mjs").write_text(
            'export const templates = '+json.dumps(templates)+'\n'
            'export default { module: "cliproxyapi", rows: [], path: [], brew: [], port: [] }\n'
            'export const fixtureRoot = "/private/tmp/flyenv-cliproxyapi-preview"\n'
        )

        vite = (resources / "vite.proof.mjs").read_text()
        assert "NodeFn|XTerm" in vite
        (base / "vite.proof.mjs").write_text(vite.replace("NodeFn|XTerm", "NodeFn"))
        composer.RESOURCES = base
        captured = base / "shots"
        composer.capture(original, captured, capture_module="cliproxyapi")
        output.mkdir(parents=True, exist_ok=True)
        log = (captured / "composer-renderer.log").read_text().splitlines()
        assert not any("renderer " in line and "Error:" in line for line in log)
        layout = [line.removeprefix("CLIPROXYAPI_LAYOUT ") for line in log
                  if line.startswith("CLIPROXYAPI_LAYOUT ")]
        receipts = [line for line in log if line.startswith("CLIPROXYAPI_PASS ")]
        shots = sorted(captured.glob("original-*.png"))
        assert len(layout) == len(shots) == 22 and len(receipts) == 2, receipts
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
