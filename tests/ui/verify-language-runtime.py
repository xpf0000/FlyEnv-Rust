"""Exercise the registered language pages, including negative service actions, in isolated AppKit windows."""
import argparse
import json
import platform
import os
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment

helpers = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait = (helpers[key] for key in ("press", "wait"))
entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
modules = [entry["id"].split(".", 1)[1] for entry in entries if entry["id"].startswith("module.")]
languages = sorted(entry["id"].split(".", 1)[1] for entry in entries
                   if entry.get("group") == "language" and entry["id"] not in {"module.php", "module.php-fpm"})
commands = {
    "bun": ("bun", "{v}"), "deno": ("deno", "deno {v}"), "dotnet": ("dotnet", "{v}"),
    "erlang": ("erl", "Erlang (SMP,ASYNC_THREADS) (BEAM) emulator version {v}"), "flutter": ("flutter", "Flutter {v} • channel stable"),
    "golang": ("go", "go version go{v} darwin/arm64"), "gradle": ("gradle", "Gradle {v}"),
    "java": ("java", 'openjdk version "{v}"'), "node": ("node", "v{v}"),
    "perl": ("perl", "This is perl 5, version 10, subversion 0 (v{v}) built for darwin"),
    "python": ("python3", "Python {v}"), "roadrunner": ("rr", "rr version {v} (build time)"),
    "ruby": ("ruby", "ruby {v} (release) [arm64-darwin]"), "rust": ("rustc", "rustc {v} (hash date)"),
    "swoole-cli": ("swoole-cli", "Swoole {v} (cli)"), "zig": ("zig", "{v}"),
}


def prepare(base, module, home, width):
    name, output = commands[module]
    bins = []
    for version in ("2.10.0", "2.9.1"):
        folder = base / module / version
        command = folder / "bin" / name
        command.parent.mkdir(parents=True)
        command.write_text("#!/bin/sh\nprintf '%s\\n' '" + output.format(v=version) + "'\n")
        command.chmod(0o755)
        if module == "golang":
            (command.parent / "gofmt").symlink_to(command)
        bins.append(command)
    owner = home / module
    owner.mkdir()
    (owner / "initialized").touch()
    preference = dict(dirs=[str(p.parent.parent) for p in bins], selected="", notes={})
    if width != 1200:
        preference["selected"] = str(bins[1] if width == 800 else base / "missing" / name)
    (owner / "preferences.json").write_text(json.dumps(preference))
    if module == "java":
        # Maven's Local tab scans its own preferences. Mirror the original
        # renderer's two fixture rows independently of the selected JDK.
        maven = home / "maven"
        maven.mkdir()
        roots = [base / "maven" / v for v in ("2.10.0", "2.9.1")]
        for folder in roots:
            mvn = folder / "bin/mvn"
            mvn.parent.mkdir(parents=True)
            mvn.write_text(f"#!/bin/sh\necho 'Apache Maven {folder.name}'\n")
            mvn.chmod(0o755)
        (maven / "preferences.json").write_text(json.dumps(dict(
            dirs=list(map(str, roots)), selected=str(roots[0] / "bin/mvn"), notes={})))
        arm = platform.machine() == "arm64"
        cpu = "aarch64" if arm else "x64"
        for name, rows in [
            ("java", [{"version": v, "type": "openjdk",
                       "url": f"https://aka.ms/download-jdk/microsoft-jdk-{v}-macos-{cpu}.tar.gz"}
                      for v in ("21.0.13.1", "17.0.21.1")]),
            ("maven", [{"version":"3.9.16","url":"https://dlcdn.apache.org/maven/maven-3/3.9.16/binaries/apache-maven-3.9.16-bin.tar.gz"}])
        ]:
            cache = home / name / "cache"
            cache.mkdir(parents=True)
            (cache.parent / "initialized").touch()
            (cache / ("versions-mac-arm64.json" if arm else "versions-mac-amd64.json")).write_text(json.dumps(rows))
    else:
        versions = {
            "node": ["24.14.0", "22.14.0"], "bun": ["1.2.2", "1.2.1"],
            "deno": ["2.1.7", "2.1.6"], "gradle": ["9.0.0", "8.14.3"],
            "golang": ["1.26.2", "1.25.7"], "rust": ["1.85.0", "1.84.0"],
            "zig": ["0.14.0", "0.13.0"], "roadrunner": ["2025.1.15", "2025.1.14"],
            "swoole-cli": ["6.2.5", "6.1.7"], "dotnet": ["10.0.405", "9.0.101"],
        }.get(module)
        if versions:
            cache = owner / "cache"
            cache.mkdir()
            arch = "arm64" if platform.machine() == "arm64" else "amd64"
            filename = f"versions-mac-{arch}.json"
            if module == "golang":
                versions = [dict(version=v, url=f"https://go.dev/dl/go{v}.darwin-{arch}.tar.gz") for v in versions]
            if module == "node":
                filename = "allVersion.json"
            if module == "dotnet":
                filename = "releases-index.json"
                versions = {"releases-index": [{"channel-version": v.rsplit(".", 1)[0], "latest-sdk": v}
                                               for v in versions]}
            (cache / filename).write_text(json.dumps(versions))
    return bins


def sandbox(base, home, module, width=1200, lang="en", theme="light"):
    home.mkdir(parents=True)
    (home / "module-visibility.json").write_text(json.dumps(dict(
        showItem={key: key == module for key in modules}, onboardingVersion=1)))
    (home / "settings.json").write_text(json.dumps(dict(
        locale="zh-CN" if lang == "zh" else "en", theme=theme, accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               SDKMAN_DIR=str(base / ".sdkman"), GVM_ROOT=str(base / ".gvm"),
               GRADLE_USER_HOME=str(base / ".gradle"))
    # Provide private package-manager fixtures for the initially selected
    # Homebrew tab. Pressing a source must never upgrade a host installation.
    managers = base / "brew-root/bin"
    managers.parent.mkdir()
    (managers.parent / "Cellar").mkdir()
    managers.mkdir()
    packages = {"erlang": "27.3.4", "perl": "5.42.0", "ruby": "3.4.5", "python": "3.14.0"}
    formulae = [dict(name=module, full_name=module, tap="homebrew/core", installed=[],
                     versions=dict(stable=packages[module]))] if module in packages else []
    for name in ("brew", "port"):
        launcher = managers / name
        launcher.write_text("""#!/bin/sh
prefix=$(dirname "$(dirname "$0")")
case "$1" in
    --cellar) echo "$prefix/Cellar" ;;
    --prefix) echo "$prefix" ;;
    info) echo 'CATALOG' ;;
    search) case "$*" in *python*) echo python ;; esac ;;
    installed|version) exit 0 ;;
    *) exit 1 ;;
esac
""".replace("CATALOG", json.dumps(formulae)))
        launcher.chmod(0o755)
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], HOMEBREW_NO_AUTO_UPDATE="1")
    return env, prepare(base, module, home, width)


def verify(base, module, shots, width, lang, theme):
    home = base / "app"
    env, bins = sandbox(base, home, module, width, lang, theme)
    profile = home / module / "preferences.json"
    original = profile.read_bytes()
    first_key = quote(str(bins[0]), safe="")
    managed = "FlyEnv 设置的环境变量" if lang == "zh" else "Environment variables set by FlyEnv"

    def shot(name):
        if not shots:
            return ""
        path = shots / f"native-{module}-{width}-{lang}-{theme}-{name}.png"
        return 'await app.wait(350)\n' + f'await app.screenshot({json.dumps(str(path))})\n'

    empty_width = """
await app.waitUntil(()=>{
  const viewport = app.layout("id:project-scroll")
  const empty = app.layout("id:project-empty")
  return viewport && empty && Math.abs(viewport.width-empty.width)<2 && Math.abs(viewport.x-empty.x)<2
}, {timeout:10000})
"""
    with live_window("App.tsx", home, env=env, startup_timeout=1800) as steps:
        steps(f'await app.setViewport({width},{600 if width == 800 else 800})\n' + press("nav-" + module)
              + wait("tab-service") + wait("tab-versions") +
              (press("tab-projects") + wait("project-add") + empty_width + shot("projects") if module != "gradle" else
               'expect(app.count("id:tab-projects")).toBe(0)\n'))
        steps(press("tab-service") + wait("service-alias-heading") + wait("service-actions-heading")
              + 'expect(app.count("id:service-controls-heading")).toBe(0)\n' + wait("select-" + first_key)
              + f'await app.waitUntil(()=>app.enabled("id:environment-{first_key}"))\n'
              + 'expect(app.count("id:notice-error")).toBe(0)\n')
        if width == 1200:
            # An empty preference takes the first valid row, which may be a
            # real host installation. Do not seed it or click a version.
            before, actual = json.loads(original), json.loads(profile.read_bytes())
            selected = actual["selected"]
            assert Path(selected).is_file() and actual == {**before, "selected": selected}, actual
            choice = quote(selected, safe="")
            steps(f'expect(app.accessibility("id:select-{choice}")?.selected).toBe(true)\n'
                  + shot("first"))
            original = profile.read_bytes()
        assert profile.read_bytes() == original
        if width in (1200, 1480):
            # Move only the test shim, keeping the displayed scan result. The
            # application must reject the obsolete target and permit a retry.
            moved = bins[0].with_name("displaced")
            bins[0].rename(moved)
            try:
                error = "Operation failed" if lang == "en" else "操作失败"
                steps(press("environment-" + first_key) + wait("notice-error") + f"""
await app.wait(420)
const toast = app.layout("id:notice-error")
expect(app.count("id:notice-error")).toBe(1)
expect(app.count("id:message-error")).toBe(0)
expect(Math.abs(toast.y-16)<1).toBe(true)
expect(Math.abs(toast.x+toast.width/2-{width/2})<1.5).toBe(true)
expect(app.accessibility("id:notice-error").label).toContain({json.dumps(error)})
""" + shot("error") + (press("notice-close") if lang == "en" else "") + """
await app.waitUntil(()=>!app.count("id:notice-error"),{timeout:15500})
await app.wait(450)
expect(app.count("id:notice-error")).toBe(0)
""")
                assert not (home / "command-env/env" / module).exists()
            finally:
                moved.rename(bins[0])
            steps(press("service-refresh")
                  + 'await app.waitUntil(()=>app.enabled("id:service-refresh"),{timeout:22000})\n'
                  + wait("environment-" + first_key))
        steps(press("environment-" + first_key)
              + f'await app.waitUntil(()=>app.accessibility("id:environment-{first_key}")?.label==={json.dumps(managed)})\n'
              + 'await app.wait(4150)\n' + shot("service"))
        assert (home / "command-env/env" / module).exists()
        for command in bins:
            key = quote(str(command), safe="")
            steps(wait("select-" + key) + f'expect(app.enabled("id:select-{key}")).toBe(false)\n'
                  + wait("open-installation-" + key) + wait("environment-" + key) + wait("note-" + key)
                  + f'await app.hover("id:details-{key}")\n' + wait("command-path-" + key)
                  + wait("command-alias-" + key) + f'expect(app.count("id:command-open-{key}")).toBe(0)\n'
                  + 'await app.keyboard.press("escape")\n')
        steps(press("note-" + first_key) + wait("edit-note-" + first_key)
              + f'await app.type("id:edit-note-{first_key}","do not persist")\n'
              + 'await app.keyboard.press("escape")\n' + wait("note-" + first_key)
              + 'await app.wait(300)\nexpect(app.texts().includes("do not persist")).toBe(false)\n')
        assert profile.read_bytes() == original
        if width == 1200:
            steps(press("service-directories") + wait("replace-scan-directory-1")
                  + 'await app.wait(330)\n'
                  # .host-edit.custom-path in the original stylesheet overrides
                  # the dialog prop. At 1200 the right edge is 600 + 500 / 2.
                  + 'const close = app.layout("id:close-scan-directories")\n'
                  + 'expect(Math.abs(close.x+close.width-850)<1).toBe(true)\n'
                  + shot("directories") + press("close-scan-directories")
                  + 'await app.waitUntil(()=>!app.count("id:scan-directories"))\n')
            assert profile.read_bytes() == original
        if width < 960:
            steps('expect(app.enabled("id:sidebar-fold")).toBe(false)\n'
                  + 'expect(app.layout("id:sidebar").width).toBe(45)\n')
        else:
            steps("""
const old = app.layout("id:sidebar").width
await app.press("id:sidebar-fold")
await app.waitUntil(()=>app.layout("id:sidebar").width===(old===45?280:45))
""" + wait("service-alias-heading") + shot("toggled") + press("sidebar-fold")
                  + 'await app.waitUntil(()=>app.layout("id:sidebar").width===old)\n')
        sources = {
            "bun": "static", "deno": "static brew", "dotnet": "static brew port",
            "erlang": "brew port", "flutter": "static", "golang": "static brew port",
            "gradle": "static brew port sdkman", "java": "static brew port sdkman",
            "node": "default fnm nvm", "perl": "brew port", "python": "brew port",
            "roadrunner": "static", "ruby": "brew port", "rust": "static brew",
            "swoole-cli": "static", "zig": "static brew port",
        }[module].split()
        steps('expect(app.count("id:tab-sdkman")).toBe(0)\n' + press("tab-versions")
              + ''.join(wait("tab-" + tab) for tab in sources)
              + f'await app.waitUntil(()=>app.accessibility("id:tab-{sources[0]}")?.selected===true)\n'
              + ''.join(f'expect(app.count("id:tab-{tab}")).toBe(0)\n'
                        for tab in ("static", "brew", "port", "sdkman") if tab not in sources)
              + (wait("change-brew-" + module) if sources[0] == "brew" else "")
              + ('await app.waitUntil(()=>app.texts().some(t=>t.startsWith("Flutter-")),{timeout:40000})\n'
                 if module == "flutter" else "")
              + shot("sources"))
        if module == "java":
            selectors = ["select-" + quote(str(base / "maven" / v / "bin/mvn"), safe="")
                         for v in ("2.10.0", "2.9.1")]
            steps(wait("catalog-homepage") + press("tab-maven") + wait("tab-local")
                  + wait("tab-static") + wait("tab-brew") + wait("tab-port") + wait("tab-maven-sdkman")
                  + "".join(wait(row) for row in selectors)
                  + f'await app.waitUntil(()=>app.accessibility("id:{selectors[0]}")?.selected===true)\n'
                  + shot("maven"))
    assert profile.read_bytes() == original


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=languages, action="append")
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--full", action="store_true")
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    assert set(languages) == set(commands), languages
    for variant in [(1200, "en", "light")] + ([(800, "zh", "dark"), (1480, "zh", "light")] if args.full else []):
        for item in args.module or languages:
            with TemporaryDirectory(prefix="flyenv-language-", dir="/private/tmp") as temp:
                print(item, *variant, flush=True)
                verify(Path(temp).resolve(), item, args.screenshots_dir, *variant)
