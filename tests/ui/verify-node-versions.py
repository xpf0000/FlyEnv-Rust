"""macOS Node versions in the real application. Requires official arm64 archives and nodejs.org."""
import argparse
import json
from pathlib import Path
import shutil
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

VERSIONS = ["25.8.0", "24.14.0", "22.14.0", "20.18.1", "18.20.8", "16.20.2", "14.21.3", "8.17.0"]
PREFIX = "node-versions-"


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def notice(message):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(message)}),{{timeout:30000}})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:30000}})\n'


def executable(path, script):
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text("#!/bin/sh\n" + script + "\n")
    path.chmod(0o700)


def managers(home):
    executable(home / "bin/fnm", r"""
case "$*" in
    --version) echo 'fnm 1.38.1'; exit 0 ;;
    ls) echo ' * v22.14.0 default'; echo ' * v20.18.1'; exit 0 ;;
esac
echo "fnm $*" >> "$HOME/commands"
echo "fnm $*"
while [ -e "$HOME/pause" ]; do /bin/sleep 0.1; done
""")
    (home / "nvm/nvm.sh").write_text(r"""
nvm() {
    case "$*" in
        --version) echo '0.40.4'; return 0 ;;
        ls*) printf '%s\n' '   v18.20.8' '-> v16.20.2' 'default -> 16 (-> v16.20.2)'; return 0 ;;
    esac
    echo "nvm $*" >> "$HOME/commands"
    echo "nvm $*"
    while [ -e "$HOME/pause" ]; do /bin/sleep 0.1; done
}
""")
    for tool, versions in [("fnm", ["22.14.0", "20.18.1"]), ("nvm", ["18.20.8", "16.20.2"])]:
        for v in versions:
            folder = f"fnm/node-versions/v{v}/installation" if tool == "fnm" else f"nvm/versions/node/v{v}"
            executable(home / folder / "bin/node", f"echo v{v}")


def until(test):
    for _ in range(6600):
        if test():
            return
        time.sleep(0.1)
    raise AssertionError("Expected private receipt was not observed")


def run(base, lang, out, archives):
    zh = lang == "zh"
    root = base / "data"
    cache = root / "node/cache"
    cache.mkdir(parents=True)
    (root / "node/initialized").touch()
    (cache / "allVersion.json").write_text(json.dumps(VERSIONS))
    for version in ("24.14.0", "22.14.0"):
        shutil.copyfile(archives / f"node-v{version}-darwin-arm64.tar.xz", cache / f"node-{version}.tar.xz")
    show_node_navigation(root)
    (root / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if zh else "en",
            theme="dark" if zh else "light", accent="#409eff")))
    (base / "Cellar").mkdir()
    (base / "nvm").mkdir()
    executable(base / "bin/brew", 'case "$1" in --cellar) echo "$HOME/Cellar" ;; *) exit 1 ;; esac')
    executable(base / "bin/port", 'exit 1')
    # The official installer is intercepted before any request. The real
    # managed PTY receives a fixed local script, never a downloaded script.
    executable(base / "bin/curl", r"""
for url in "$@"; do :; done
case "$*" in
  *https://fnm.vercel.app/install) name=fnm ;;
  *https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.4/install.sh) name=nvm ;;
  *) exit 94 ;;
esac
echo "$name" >> "$HOME/installer"
echo "echo 'curl -fsSL $url | bash'"
echo 'exec /bin/sleep 40'
""")
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               HOMEBREW_PREFIX=str(base), PATH=str(base / "bin") + ":" +
               ":".join(p for p in env["PATH"].split(":") if not p.startswith("/opt/")))

    def shot(suffix=""):
        name = out / f"{lang}-node-versions{suffix}.png"
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(name))})\n'

    def hover(version):
        return f'await app.hover("id:{PREFIX}copy-{version}")\nawait app.wait(720)\n'

    def change(v):
        return press(PREFIX + "change-" + v)

    def local(v):
        return root / f"node/nodejs/v{v}/bin/node"

    def current(v):
        link = root / "command-env/env/node/bin/node"
        return link.is_file() and link.resolve() == local(v)

    def dialog(yes):
        label = ("确定" if zh else "Confirm") if yes else ("取消" if zh else "Cancel")
        return f'app.onDialog(()=>"{label}")\n'

    def launch():
        return live_window("App.tsx", root, env=env, startup_timeout=900)

    enter = f'await app.setViewport({900 if zh else 1200},800)\n' + press("nav-node") + wait("node-tabs") + press("tab-versions")
    v1, v2 = "24.14.0", "22.14.0"
    def note_key(path, version):
        return json.dumps(["node", version, str(path), str(path.parent.parent)], separators=(",", ":"))

    # The removable release shares both a version and a binary path with
    # distinct historical notes. A scan alone has no authority to remove any.
    preferences = root / "node/preferences.json"
    survivors = {
        note_key(local(v2), "22.13.1"): "previous binary",
        note_key(base / "other/bin/node", v2): "other root",
        note_key(local(v1), v1): "current path",
    }
    notes = {**survivors, note_key(local(v2), v2): "retire me"}
    preferences.write_text(json.dumps(dict(dirs=[], selected="", notes=notes)))

    def saved_notes():
        return json.loads(preferences.read_text())["notes"]

    with launch() as steps:
        steps(enter + wait(PREFIX + "row-" + v1) + 'await app.hover("id:tab-default")\n' + shot("-catalog")
              + f'expect(app.count("id:{PREFIX}row-14.21.3")).toBe(0)\n' + change(v1))
        until(lambda: current(v1))
        steps(change(v2))
        until(lambda: local(v2).is_file())
        steps(wait(PREFIX + "change-" + v2) + 'await app.hover("id:tab-default")\nawait app.wait(4600)\n' + shot() + hover(v2) + shot("-hover"))
        assert current(v1)
        steps(f'await app.type("id:{PREFIX}search","v20.18.1")\nawait app.keyboard.press("Tab")\n' + gone(PREFIX + "row-" + v1)
              + wait(PREFIX + "row-20.18.1") + shot("-search")
              + press("tab-fnm") + wait(PREFIX + "fnm-missing") + press("tab-default")
              + wait(PREFIX + "row-20.18.1") + f'expect(app.count("id:{PREFIX}row-24.14.0")).toBe(0)\n'
              + press(PREFIX + "clear")
              + hover(v2) + press(PREFIX + "current-" + v2))
        until(lambda: current(v2))
        if args.download:
            # A competing destination between download and publish must be
            # preserved. This also captures real progress and a retryable error.
            dest = root / "node/nodejs/v25.8.0"
            steps(change("25.8.0") + wait(PREFIX + "progress-25.8.0")
                  + 'await app.waitUntil(()=>app.texts().some(x=>x.endsWith("%") && parseInt(x)>=37),{timeout:80000})\n'
                  + shot("-progress"))
            dest.mkdir()
            (dest / "foreign").write_text("untouched")
            until(lambda: not list(dest.parent.glob(".transfer-*")))
            steps(wait(PREFIX + "change-25.8.0")
                  + notice("安装目录已存在" if zh else "Installation directory already exists") + shot("-occupied"))
            assert (dest / "foreign").read_text() == "untouched" and not (dest / "bin/node").exists()
            (dest / "foreign").unlink()
            dest.rmdir()
        steps(hover(v2) + press(PREFIX + "current-" + v2))
        until(lambda: not (root / "command-env/env/node").is_symlink())
        steps(hover(v1) + press(PREFIX + "current-" + v1))
        until(lambda: current(v1))
        steps(dialog(False) + change(v2) + 'await app.wait(500)\n')
        assert local(v2).is_file() and saved_notes() == notes
        steps(dialog(True) + change(v2))
        until(lambda: not local(v2).exists())
        until(lambda: saved_notes() == survivors)
        assert local(v1).is_file() and current(v1)
        print(lang, "official SHA-256 install, PATH activate/switch/clear, search and uninstall passed", flush=True)
        steps('await app.wait(4300)\n')
        for tool in ("fnm", "nvm"):
            steps(press("tab-" + tool) + wait(PREFIX + tool + "-missing") + shot("-" + tool + "-missing")
                  + press("tab-port") + shot("-" + tool + "-source") + press("tab-shell")
                  + dialog(True) + press(PREFIX + "installer") + wait(PREFIX + "terminal"))
            until(lambda: (base / "installer").exists() and tool in (base / "installer").read_text().splitlines())
            steps(shot("-" + tool + "-installer") + press(PREFIX + "end") + gone(PREFIX + "terminal")
                  + wait(PREFIX + tool + "-missing"))
        managers(base)
        for tool, target in (("fnm", "20.18.1"), ("nvm", "18.20.8")):
            action = "default" if tool == "fnm" else "alias default"
            (base / "pause").touch()
            steps(press("tab-" + tool) + press(PREFIX + "refresh") + wait(PREFIX + "row-" + target)
                  + wait(PREFIX + "row-14.21.3") + shot("-" + tool) + hover(target) + shot("-" + tool + "-hover")
                  + dialog(True) + press(PREFIX + "current-" + target) + wait(PREFIX + "terminal"))
            until(lambda: (base / "commands").is_file() and f"{tool} {action} {target}" in (base / "commands").read_text())
            steps(shot("-" + tool + "-running") + press("tab-default") + wait(PREFIX + "row-" + v1)
                  + press("tab-projects") + press("tab-versions") + press("tab-" + tool) + wait(PREFIX + "terminal"))
            (base / "pause").unlink()
            ok = "确定" if zh else "OK"
            steps(f'await app.waitFor("label:{ok}",{{timeout:12000}})\n' + shot("-" + tool + "-finished")
                  + press(PREFIX + "end") + wait(PREFIX + "row-" + target))
            assert (base / "commands").read_text().count(f"{tool} {action} {target}") == 1
            (base / "pause").touch()
            steps(dialog(True) + change("25.8.0") + wait(PREFIX + "terminal"))
            until(lambda: f"{tool} install 25.8.0" in (base / "commands").read_text())
            steps(press(PREFIX + "end") + gone(PREFIX + "terminal") + wait(PREFIX + "row-" + target))
            assert (base / "commands").read_text().count(f"{tool} install 25.8.0") == 1
            (base / "pause").unlink()
        print(lang, "manager views, default commands, reattachment and cancel passed", flush=True)
    if args.download:
        # A stale entry in the private cache returns a real HTTP error from the publisher.
        (cache / "allVersion.json").write_text(json.dumps(["25.8.9999", *VERSIONS]))
    with launch() as steps:
        steps(enter + wait(PREFIX + "row-18.20.8") + wait(PREFIX + "row-14.21.3")
              + 'expect(app.accessibility("id:tab-nvm")?.selected).toBe(true)\n')
        if args.download:
            steps(press("tab-default") + change("25.8.9999") + notice("下载失败" if zh else "Download failed")
                  + wait(PREFIX + "change-25.8.9999") + shot("-failed"))
            assert not (root / "node/nodejs/v25.8.9999").exists()
    assert saved_notes() == survivors
    assert not (base / ".zshrc").exists() and not (base / ".bashrc").exists()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--download", action="store_true", help="Also fetch the official 25.8.0 archive and exercise a publication conflict")
    parser.add_argument("--archives", type=Path, required=True)
    parser.add_argument("--lang", choices=["en", "zh"])
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for language in ([args.lang] if args.lang else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="node-versions-", dir="/private/tmp") as tmp:
            run(Path(tmp).resolve(), language, output, args.archives.resolve())
