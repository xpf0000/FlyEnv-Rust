"""Replay the original Ruby/Perl views in the isolated language-pair capture slot on macOS."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import sys
import tempfile

RESOURCES = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def profile(module):
    ruby = module == "ruby"
    versions, port = (("3.3.5", "2.6.10"), 56330) if ruby else (("5.38.4", "5.34.3"), 56538)
    base = "/private/tmp/flyenv-ruby-perl/" + module
    rows, projects = [], []
    for i, version in enumerate(versions):
        root = base + "/versions/" + version
        binary = root + "/bin/" + module
        rows.append(dict(version=version, path=root, bin=binary, enable=True))
        projects.insert(0, dict(
            id=f"{module}{i+1}", path=f"{base}/{module.title()} project {i+1}",
            comment=f"Private {module.title()} HTTP {i+1}", isService=True,
            binBin=binary, binVersion=version, binPath=root,
            runCommand=f"exec {module} server." + ("rb" if ruby else "pl"),
            runFile="", commandType="command", projectPort=port+i, additionalProjectPorts=[],
            configPath=[], logPath=[], pidPath="", isSudo=False, envVarType="none", envVar="",
            envFile="", runInTerminal=False))

    def package(name, version):
        return dict(name=name, version=version, installed=False)

    brew = ([package("ruby", "3.4.1"), package("ruby@3.3", "3.3.5")] if ruby
            else [package("perl", "5.38.4")])
    ports = ("ruby33", "ruby26") if ruby else ("perl5.38", "perl5.34")
    return dict(module=module, rows=rows, projects=projects, path=[], brew=brew,
                port=[package(name, version) for name, version in zip(ports, versions)])


def capture(original, output, fixtures, alias_dialogs=False):
    output.mkdir(parents=True, exist_ok=True)
    snapshots = {}
    for module in ("ruby", "perl"):
        data = profile(module)
        if fixtures:
            data.update(json.loads((fixtures / f"{module}-profiles.json").read_text()))
        if data["module"] != module or not data["projects"] or not data["rows"]:
            raise ValueError("Expected a nonempty private snapshot for " + module)
        if alias_dialogs:
            data["aliasDialogs"] = True
            data["path"] = [str(Path(data["rows"][1]["bin"]).parent)]
            for row in data["rows"]:
                row["typeFlag"] = module
        snapshots[module] = data
    with tempfile.TemporaryDirectory(prefix="flyenv-ruby-perl-renderer-") as work:
        root = Path(work)
        src = subprocess.check_output(["git", "-C", original, "archive", PIN, "src", "package.json",
                                       "postcss.config.mjs", "tailwind.config.ts"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=src, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        # Keep the common Vite aliases, Electron sandbox and original source unchanged.
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs"):
            shutil.copyfile(RESOURCES / name, root / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs"):
            shutil.copyfile(RESOURCES / ("ruby-perl-" + suffix), root / ("bun-deno-" + suffix))
        if alias_dialogs:
            shutil.copyfile(RESOURCES / "path-alias-captures.cjs", root / "bun-deno-captures.cjs")
        (root / "index.html").write_text((RESOURCES / "index.html").read_text().replace(
            "/renderer.mjs", "/service-renderer.mjs"))
        (root / "error.log").touch()  # Watched by the isolated host, never opened by these views.
        (root / "bun-deno-snapshots.json").write_text(json.dumps(snapshots))
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_CAPTURE_VIEWS="bun-deno", HOME=str(home), TMPDIR=str(home/"tmp")+"/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        subprocess.run([electron, "vite.proof.mjs"], cwd=root, check=True,
                       env={**env, "ELECTRON_RUN_AS_NODE": "1"})
        result = subprocess.run([electron, f"--user-data-dir={home/'userData'}",
                                 "--disable-background-networking", "--no-first-run", "host.cjs"],
                                cwd=root, env=env, stdout=subprocess.PIPE, text=True, timeout=180)
        print(result.stdout, end="", flush=True)
        result.check_returncode()
        (output / "ruby-perl-renderer.log").write_text(result.stdout)
        for shot in root.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=RESOURCES.parents[3] / "FlyEnv")
    parser.add_argument("--fixtures", type=Path, help="Private ruby-profiles.json and perl-profiles.json")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--alias-dialogs", action="store_true", help="Capture original ServiceManager PATH and alias actions")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve(), args.fixtures, args.alias_dialogs)
