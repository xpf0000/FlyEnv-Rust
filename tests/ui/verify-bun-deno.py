"""Run private HTTP projects through the normal macOS Bun and Deno pages."""
import argparse
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\n'


def press(name):
    if name.startswith("project-more-"):
        return 'await app.scroll("id:project-scroll",940)\n' + wait(name) + f'await app.press("id:{name}")\n'
    for prefix in ("project-logs-", "project-edit-", "project-environment-"):
        if name.startswith(prefix):
            return press("project-more-" + name[len(prefix):]) + wait(name) + f'await app.press("id:{name}")\n'
    return wait(name) + f'await app.press("id:{name}")\n'


def label(value):
    return f'await app.waitFor({json.dumps("text:" + value)},{{timeout:20000}})\n'


def field(name, value):
    return f'await app.clear("id:{name}")\nawait app.type("id:{name}",{json.dumps(str(value))})\n'


def action(name, title):
    return (f'await app.waitUntil(()=>app.count("id:{name}")>0 && app.enabled("id:{name}") && '
            f'app.accessibility("id:{name}")?.label==="{title}",{{timeout:75000}})\n')


def ready(port):
    deadline = time.monotonic() + 15
    while True:
        client = HTTPConnection("127.0.0.1", port, timeout=1)
        try:
            client.request("GET", "/")
            return json.loads(client.getresponse().read())
        except (HTTPException, OSError):
            if time.monotonic() > deadline:
                raise
            time.sleep(0.08)
        finally:
            client.close()


def closed(port):
    with socket.socket() as check:
        assert check.connect_ex(("127.0.0.1", port)) != 0


def workflow(base, mod, bins, versions, archive, shots):
    name = mod.capitalize()
    home = base / "app"
    home.mkdir(parents=True)
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(node=False, bun=mod == "bun", deno=mod == "deno")
    visible.write_text(json.dumps(prefs))
    env = application_environment(base, base / "fnm", base / "nvm")
    managers = base / "managers"
    (managers / "Cellar").mkdir(parents=True)
    (managers / "isolated-test").touch()
    shutil.copyfile(root / "tests/fixtures/deno-catalog/brew", managers / "brew")
    (managers / "brew").chmod(0o700)
    user = base / "user"
    user.mkdir()
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], DO_NOT_TRACK="1", DENO_NO_UPDATE_CHECK="1",
               HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user),
               HOMEBREW_CELLAR=str(managers / "Cellar"), HOMEBREW_CACHE=str(base / "cache"))
    assert shutil.which("brew", path=env["PATH"]) == str(managers / "brew")
    owner = home / mod
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    # The live catalog retains only one patch per series. Keep the selected
    # archive versions available independently of newer patch releases.
    (owner / "cache/versions-mac-arm64.json").write_text(json.dumps(versions))
    doc = owner / "projects.json"
    with socket.socket() as a, socket.socket() as b:
        for sock in (a, b):
            sock.bind(("127.0.0.1", 0))
        ports = [s.getsockname()[1] for s in (a, b)]
    rows, folders, projects, active = [], [], [], []
    for i, src in enumerate(bins):
        folder = base / f"{name} project {i + 1}"
        folder.mkdir()
        folders.append(folder)
        binary = base / "versions" / versions[i] / mod
        binary.parent.mkdir(parents=True)
        shutil.copy2(src, binary)
        rows.append(dict(version=versions[i], path=str(binary.parent), bin=str(binary), enable=True))
        (folder / "fixture.env").write_text(f'HOME="{folder}"\nDENO_DIR="{folder / "private-cache"}"\n'
                                            f'TEST_LABEL={mod}-{i}\n')
        body = ('const data=[process.pid,Bun.version,process.cwd(),process.env.TEST_LABEL];\n'
                'Bun.serve({port:PORT,hostname:"127.0.0.1",fetch:()=>Response.json(data)});'
                if mod == "bun" else
                'const data=[Deno.pid,Deno.version.deno,Deno.cwd(),Deno.env.get("TEST_LABEL")];\n'
                'Deno.serve({port:PORT,hostname:"127.0.0.1"},()=>Response.json(data));')
        (folder / "server.js").write_text(f'console.log("Started {name} {i}");\n' + body.replace("PORT", str(ports[i])))
    (owner / "preferences.json").write_text(json.dumps(dict(dirs=[r["path"] for r in rows], selected="", notes={})))

    def shot(state):
        return f'await app.screenshot({json.dumps(str(shots / (mod + "-" + state + ".png")))})\n'

    def toggle(i, start):
        target = "project-run-" + projects[i]["id"]
        steps(action(target, "Start" if start else "Stop") + press(target) + action(target, "Stop" if start else "Start"))
        if not start:
            closed(ports[i])
            return
        info = ready(ports[i])
        assert info[1:] == [versions[i], str(folders[i]), f"{mod}-{i}"], info
        assert int(subprocess.check_output(["/usr/sbin/lsof", "-anP", f"-tiTCP:{ports[i]}",
                                            "-sTCP:LISTEN"], text=True).strip()) == info[0]
        print(mod, versions[i], info[0], ports[i], flush=True)
        return info

    first = versions[0]
    enter = press("nav-" + mod) + wait(mod + "-tabs") + wait("project-add")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + shot("empty") + press("tab-service")
              + "".join(wait("select-" + quote(r["bin"], safe="")) for r in rows)
              + shot("service") + press("tab-projects"))
        for i, row in enumerate(rows):
            option = versions[i] + "-" + row["bin"]
            note = f"Private {name} HTTP {i + 1}"
            command = ("exec bun run server.js" if mod == "bun" else
                       f"exec deno run --no-config --no-prompt --cached-only --allow-env=TEST_LABEL --allow-net=127.0.0.1:{ports[i]} server.js")
            steps(press("project-add") + (shot("add") if not i else "") + field("project-directory", folders[i]) + field("project-comment", note)
                  + press("project-runtime") + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
                  + field("project-command", command) + 'await app.scroll("id:project-editor-fields",730)\n' + field("project-port", ports[i])
                  + press('project-env-mode-file')
                  + field("project-env-file", "fixture.env") + press("project-save") + label(note))
            entry = next(e for e in json.loads(doc.read_text()) if e["comment"] == note)
            assert entry["runCommand"] == command, entry["runCommand"]
            assert entry["binBin"] == row["bin"] and entry["binVersion"] == row["version"]
            assert entry["projectPort"] == ports[i] and entry["envVarType"] == "file"
            runtime = Path(entry["binPath"])
            dirs = ":".join(str(d) for d in (runtime, runtime/"bin", runtime/"sbin") if d.is_dir())
            expected = f'#!/bin/zsh\nexport PATH="{dirs}:$PATH" #FlyEnv-ID-{entry["id"]}'
            assert (folders[i]/".flyenv").read_text() == expected
            projects.append(entry)
        top = projects[1]["id"]
        other = projects[0]["id"]
        def quick():
            return (field("project-search", " ") + 'await app.keyboard.press("tab")\n' * 3
                    + 'await app.keyboard.press("f2")\n'
                    + f'if (!app.count("id:project-quick-port-{top}")) await app.keyboard.press("space")\n'
                    + wait("project-quick-port-" + top))
        def move_down(first, second, capture=False):
            slider = "project-position-" + first
            steps(press("project-more-" + first) + wait("project-sort-" + first)
                  + f'expect(app.enabled("id:project-terminal-{first}")).toBe(true)\n'
                  + (shot("menu") if capture else "") + press("project-sort-" + first) + wait(slider)
                  + (shot("sort") if capture else "") + f'await app.drag("id:{slider}",{{y:95}})\n'
                  + f'await app.waitUntil(()=>app.layout("id:project-row-{second}").y<app.layout("id:project-row-{first}").y)\n'
                  + (shot("moved") if capture else ""))
            assert json.loads(doc.read_text())[0]["id"] == first
            steps('await app.keyboard.press("escape")\nawait app.waitUntil(()=>app.enabled("id:project-add"))\n')
            assert json.loads(doc.read_text())[0]["id"] == second
        steps(shot("projects") + f'await app.hover("id:project-row-{top}")\n' + shot("hover"))
        move_down(top, other, True)
        move_down(other, top)
        steps('await app.scroll("id:project-scroll",-940)\n' + quick() + shot("quick") + press("project-quick-version-" + top) + shot("versions")
              + 'await app.keyboard.press("escape")\n'
              + field("project-quick-port-" + top, "65536")
              + f'await app.submit("id:project-quick-port-{top}")\n'
              + label("Use decimal integers from 1 to 65535, with no duplicates or matches with the primary port.") + shot("invalid")
              + 'await app.keyboard.press("escape")\n' + wait("project-run-" + top)
              + 'await app.clear("id:project-search")\n')
        assert json.loads(doc.read_text()) == projects[::-1]
        (shots / (mod + "-profiles.json")).write_text(json.dumps(dict(rows=rows, path=[], projects=projects[::-1])))
        for i in range(2):
            active.append(toggle(i, True))
        steps('await app.hover("id:project-add")\n' + shot("running") + press("project-logs-" + projects[0]["id"]) + wait("project-log-editor")
              + shot("log") + 'await app.keyboard.press("escape")\nawait app.waitUntil(()=>!app.count("id:project-file-tabs"))\n')
        assert f"Started {name} 0" in (owner / "project-logs" / (projects[0]["id"] + ".out.log")).read_text()
        restart = projects[0]["id"]
        steps(press("project-restart-" + restart) + action("project-run-" + restart, "Stop"))
        before = active[0]
        active[0] = ready(ports[0])
        assert active[0][0] != before[0] and active[0][1:] == before[1:]
        assert ready(ports[1]) == active[1]
        steps(press("project-more-" + top) + wait("project-terminal-" + top)
              + f'expect(app.enabled("id:project-terminal-{top}")).toBe(false)\n' + shot("running-menu")
              + 'await app.keyboard.press("escape")\n')
        env_file = folders[1] / ".flyenv"
        env_file.unlink()  # Simulate external removal after automatic creation.
        steps(press("project-environment-" + top) + wait("project-environment-editor")
              + 'expect(app.enabled("id:config-save")).toBe(false)\n' + press("project-file-close"))
        assert not env_file.exists()
        env_file.write_text("#!/bin/zsh\n# preserved\n")
        steps(press("project-environment-" + top) + wait("project-environment-editor")
              + 'expect(app.count("id:config-default")).toBe(0)\n'
              + 'expect(app.count("id:project-file-tabs")).toBe(0)\n'
              + 'expect(app.enabled("id:config-save")).toBe(true)\n' + shot("environment")
              + 'await app.paste("id:project-environment-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
              + 'await app.paste("id:project-environment-editor",{text:"# edited"})\n'
              + press("config-save") + 'await app.waitUntil(()=>app.enabled("id:project-file-close"))\n'
              + press("project-file-close"))
        assert env_file.read_text() == "# edited"
        assert ready(ports[1]) == active[1]
        quick_note = "Quick comment"
        steps(quick() + field("project-quick-comment-" + top, quick_note)
              + f'await app.submit("id:project-quick-comment-{top}")\n' + label(quick_note)
              + 'await app.clear("id:project-search")\n')
        assert env_file.read_text() == "# edited"
        projects[1]["comment"] = quick_note
        assert json.loads(doc.read_text()) == projects[::-1] and ready(ports[1]) == active[1]
        first_env = folders[0] / ".flyenv"
        original = first_env.read_bytes()
        first_env.unlink()
        note = "Edited label"
        steps(press("project-edit-" + projects[0]["id"]) + shot("edit") + field("project-comment", note)
              + press("project-save") + label(note))
        assert first_env.read_bytes() == original  # Full edit repairs a missing file, even on a comment change.
        projects[0]["comment"] = note
        # The full editor restarts even for a comment-only save. The quick
        # edit above must leave both the process and environment untouched.
        previous = active[0]
        active[0] = ready(ports[0])
        assert active[0][0] != previous[0] and active[0][1:] == previous[1:]
        assert ready(ports[1]) == active[1]
        steps(press("tab-versions") + wait("package-" + first)
              + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("static"))
        if mod == "deno":
            steps(press("tab-brew") + wait("copy-catalog-brew-deno-2.9.9") + shot("brew"))
            calls = (managers / "calls").read_text()
            assert calls.index("brew search -q --formula /^deno$/") < calls.index("brew info --json --formula deno")
        else:
            steps('expect(app.count("id:tab-brew")).toBe(0)\n')
        steps(press("tab-projects"))
        assert ready(ports[1]) == active[1]
        toggle(1, False)
        assert ready(ports[0]) == active[0]
        toggle(0, False)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + label(note))
        assert json.loads(doc.read_text()) == projects[::-1]
        toggle(0, True)
        toggle(0, False)
        if mod == "deno":
            button = "change-brew-deno"
            steps(press("tab-versions") + press("tab-brew") + action(button, "Install"))
            for verb, after in [("install", "Uninstall"), ("uninstall", "Install")]:
                command = f"{managers / 'brew'} {verb} --formula --verbose homebrew/core/deno"
                prompt = json.dumps("Run this package operation?\n" + command)
                decision = (f'app.onDialog(d=>d.message==={prompt} ? "Confirm" : "Cancel")\n'
                            if verb == "uninstall" else 'app.onDialog(()=>"Cancel")\n')
                steps(decision + press(button) + wait("brew-task-terminal")
                      + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:23000})\n'
                      + press("brew-task-end") + action(button, after))
                assert (managers / "brew-deno").exists() == (verb == "install")
            steps(press("tab-static"))
        if archive:
            package = "package-" + first
            cache = owner / "cache" / (mod + "-" + first + ".zip")
            shutil.copyfile(archive, cache)
            installed = owner / "packages" / (mod + "-" + first) / mod
            install = action(package, "Install " + name + "-" + first)
            uninstall = action(package, "Uninstall " + name + "-" + first)
            steps(press("tab-versions") + install + press(package) + uninstall + shot("installed"))
            assert installed.is_file()
            steps(press("tab-service") + wait("select-poc-" + first)
                  + wait("select-" + quote(rows[0]["bin"], safe="")) + press("tab-versions") + uninstall)
            steps(press(package) + wait("version-delete-force") + shot("prompt") + press("version-delete-force") + wait("version-delete-input"))
            steps('await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                  + shot("confirmed") + press("version-delete-confirm") + install)
            assert not installed.parent.exists() and cache.is_file()
            assert json.loads(doc.read_text()) == projects[::-1] and Path(rows[0]["bin"]).is_file()
        # Upgrade at the same path while stopped. The saved binding must remain
        # identifiable and a deliberate selection must accept the new version.
        binary = Path(rows[1]["bin"])
        binary.unlink()
        shutil.copy2(bins[0], binary)
        suffix = quote(str(binary), safe="")
        steps(press("tab-service") + wait("select-" + suffix)
              + 'await app.waitUntil(()=>app.enabled("id:service-refresh"),{timeout:25000})\n'
              + press("service-refresh")
              + 'await app.waitUntil(()=>app.accessibility("id:select-' + suffix
              + '")?.label?.includes("' + first + '"),{timeout:35000})\n' + press("tab-projects")
              + press("project-edit-" + projects[1]["id"]) + label(versions[1] + " · " + str(binary))
              + press("project-runtime") + label(first + "-" + str(binary))
              + f'await app.press({json.dumps("text:" + first + "-" + str(binary))})\n'
              + press("project-save") + 'await app.waitUntil(()=>!app.count("id:project-save"))\n')
        assert json.loads(doc.read_text())[0]["binVersion"] == first
        assert env_file.read_text() == "# edited\n" + expected.split("\n", 1)[1]
        versions[1] = first
        toggle(1, True)
        toggle(1, False)
    for port in ports:
        closed(port)
    print(mod, "projects, isolated versions, sources, PID and reopen passed. Archive:", bool(archive), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for mod, versions in (("bun", "1.3.14 1.2.23"), ("deno", "2.9.9 2.4.5")):
        parser.add_argument("--" + mod, type=Path, nargs=2, required=True, help=versions)
        parser.add_argument("--" + mod + "-archive", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="js-window-", dir="/tmp") as tmp:
        for mod, versions in (("bun", ["1.3.14", "1.2.23"]), ("deno", ["2.9.9", "2.4.5"])):
            workflow(Path(tmp).resolve() / mod, mod, getattr(args, mod), versions, getattr(args, mod + "_archive"), shots)
