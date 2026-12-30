"""Verify Gradle service and four Vue sources using existing tools and a private profile."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, label = (ui[key] for key in ("wait", "press", "label"))


def release(binary, env, base):
    text = subprocess.check_output([binary, "--version"], text=True, timeout=20, env=env, cwd=base)
    return re.search(r"Gradle (\d+(?:\.\d+){1,4})", text).group(1)


def sources(base, owner, env):
    runpy.run_path(str(Path(__file__).with_name("verify-sdkman-gradle.py")))["prepare"](base / ".sdkman")
    cache = owner / "cache"
    cache.mkdir()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(["9.0.0", "8.14.3"]))
    tools = base / "managers"
    keg = tools / "Cellar/gradle/9.0.0"
    keg.mkdir(parents=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
    formula = dict(name="gradle", full_name="gradle", tap="homebrew/core", outdated=False,
                   versions=dict(stable="9.0.0"), installed=[dict(version="9.0.0")])
    for tool, cases in {
        "brew": f'''
            "--cellar") dirname "$0" | sed 's,$,/Cellar,' ;;
            "--prefix") dirname "$0" ;;
            "search -q --formula /^gradle$/") echo gradle ;;
            "info --json=v2 --formula homebrew/core/gradle"|"info --json=v2 --installed --formula") echo '{json.dumps(dict(formulae=[formula]))}' ;;
            "outdated --json=v2 --formula homebrew/core/gradle") echo '{json.dumps(dict(formulae=[]))}' ;;
            "info --json --formula gradle") echo '{json.dumps([formula])}' ;;
        ''',
        "port": '''
            "search --name --line --regex ^gradle$") printf 'gradle\\t9.0.0\\tjava\\tAn open-source build system that is based on the Groovy language\\n' ;;
            "installed gradle") echo '  gradle @9.0.0_0 (active)' ;;
        ''',
    }.items():
        program = tools / tool
        program.write_text('#!/bin/sh\necho "$*" >> "$0.calls"\ncase "$*" in\n' + cases + '\n*) exit 2 ;;\nesac\n')
        program.chmod(0o700)
    env["PATH"] = str(tools) + os.pathsep + env["PATH"]


def verify(base, bins, java, shots):
    home = base / "Library/Application Support/FlyEnv"
    owner = home / "gradle"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, gradle=True)
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               SDKMAN_DIR=str(base / ".sdkman"), JAVA_HOME=str(java),
               JAVA_TOOL_OPTIONS="-Duser.home=" + str(base), GRADLE_USER_HOME=str(base / ".gradle"))
    sources(base, owner, env)
    # Use APFS clones so paths in screenshots and all Gradle writes stay isolated.
    copies = []
    for index, original in enumerate(bins):
        src = original.resolve(strict=True)
        assert src.name == "gradle" and src.parent.name == "bin"
        assert (src.parent.parent / "lib").is_dir()
        dest = base / "tools" / str(index)
        dest.parent.mkdir(exist_ok=True)
        subprocess.run(["/bin/cp", "-cR", src.parent.parent, dest], check=True)
        copies.append(dest / "bin/gradle")
    bins = copies
    versions = [release(p, env, base) for p in bins]
    assert len(set(versions)) == 2
    env["PATH"] += os.pathsep + str(bins[1].parent)
    (owner / "preferences.json").write_text(json.dumps(dict(
        dirs=[str(p.parent) for p in bins], selected=str(bins[1]), notes={})))
    check = (press("nav-gradle") + wait("gradle-tabs") + wait("tab-service") + wait("tab-versions")
             + "".join(f'expect(app.count("id:{item}")).toBe(0)\n' for item in
                       ("switch-gradle", "tab-projects", "tab-create", "tab-logs", "tab-config")))
    for p, version in zip(bins, versions):
        key = quote(str(p), safe="")
        check += wait("select-" + key) + label(version) + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
    key = quote(str(bins[0]), safe="")
    confirm = 'app.onDialog(()=>"Confirm")\n'
    for locale in ("en", "zh"):
        zh = locale == "zh"
        (home / "settings.json").write_text(json.dumps(dict(
            locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))

        def shot(state):
            file = shots / f"{locale}-gradle-{state}.png"
            return 'await app.wait(350)\n' + f'await app.screenshot({json.dumps(str(file))})\n'

        with live_window("App.tsx", home, env=env, startup_timeout=900, private_profile=True) as steps:
            steps(f'await app.setViewport({900 if zh else 1200},800)\n' + check + label("别名" if zh else "Alias"))
            if not zh:
                steps(press("service-directories") + wait("add-scan-directory") + shot("directories")
                      + press("close-scan-directories") + f'expect(app.enabled("id:select-{key}")).toBe(false)\n' + press("note-" + key)
                      + f'await app.type("id:edit-note-{key}", "Local")\nawait app.submit("id:edit-note-{key}")\n'
                      + label("Local") + confirm + press("environment-" + key)
                      + f'await app.waitUntil(()=>app.accessibility("id:environment-{key}")?.label==="Environment variables set by FlyEnv",{{timeout:20000}})\n'
                      + 'await app.wait(4200)\n')
                slot = home / "command-env/env/gradle"
                assert slot.resolve(strict=True) == bins[0].parent.parent
                assert (slot / "bin/gradle").resolve(strict=True) == bins[0]
                steps(f'await app.hover("id:details-{key}")\n' + press("command-alias-" + key)
                      + press("alias-add") + wait("alias-name") + 'await app.type("id:alias-name","gradletest")\n'
                      + confirm + press("alias-save") + label("gradletest") + 'await app.wait(4200)\n'
                      + shot("alias") + press("alias-close"))
            steps(label("Local") + label("gradletest") + shot("service"))
            assert release(home / "command-env/alias/gradletest", env, base) == versions[0]
            for name in [".bashrc", ".zshrc"]:
                text = (base / name).read_text()
                assert text.count("# >>> FlyEnv managed commands >>>") == 1
                assert f'export GRADLE_HOME="{bins[0].parent.parent}"' in text, text
            steps(press("tab-versions") + wait("tab-static") + wait("tab-brew") + wait("tab-port") + wait("tab-sdkman")
                  + 'expect(app.count("id:tab-local")).toBe(0)\n' + label("是否安装" if zh else "Installed")
                  + wait("copy-package-9.0.0") + wait("copy-package-8.14.3") + shot("static")
                  + press("tab-brew") + wait("copy-catalog-brew-gradle-9.0.0") + shot("homebrew")
                  + press("tab-port") + wait("copy-catalog-port-gradle-9.0.0") + shot("macports")
                  + press("tab-sdkman") + wait("sdkman-gradle-installed-9.0.0") + wait("sdkman-gradle-copy-8.14.3")
                  + label("是否安装" if zh else "Installed") + shot("sdkman")
                  + press("tab-service") + wait("select-" + key) + press("tab-versions")
                  + wait("sdkman-gradle-installed-9.0.0"))
    assert "search -q --formula /^gradle$/" in (base / "managers/brew.calls").read_text().splitlines()
    assert "search --name --line --regex ^gradle$" in (base / "managers/port.calls").read_text().splitlines()
    print("Gradle", versions, "profile, alias, four sources and restart passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gradle", type=Path, nargs=2, required=True)
    parser.add_argument("--java-home", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
        verify(Path(tmp).resolve(), args.gradle, args.java_home.resolve(strict=True), output)
