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
    shutil.copyfile(root / "tests/fixtures/server-catalog/manager.py", managers / "brew")
    (managers / "brew").chmod(0o700)
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], DO_NOT_TRACK="1", DENO_NO_UPDATE_CHECK="1")
    assert shutil.which("brew", path=env["PATH"]) == str(managers / "brew")
    owner = home / mod
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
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
            option = versions[i] + " · " + row["bin"]
            note = f"Private {name} HTTP {i + 1}"
            command = ("exec bun run server.js" if mod == "bun" else
                       f"exec deno run --no-config --no-prompt --cached-only --allow-env=TEST_LABEL --allow-net=127.0.0.1:{ports[i]} server.js")
            steps(press("project-add") + field("project-directory", folders[i]) + field("project-comment", note)
                  + press("project-runtime") + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
                  + field("project-command", command) + field("project-port", ports[i])
                  + 'await app.press("text:Advanced")\nawait app.press("text:None")\n'
                  + 'await app.press("text:Environment file")\n'
                  + field("project-env-file", "fixture.env") + press("project-save") + label(note))
            entry = next(e for e in json.loads(doc.read_text()) if e["comment"] == note)
            assert entry["binBin"] == row["bin"] and entry["binVersion"] == row["version"]
            assert entry["projectPort"] == ports[i] and entry["envVarType"] == "file"
            projects.append(entry)
        steps(shot("projects"))
        (shots / (mod + "-profiles.json")).write_text(json.dumps(dict(rows=rows, path=[], projects=projects[::-1])))
        for i in range(2):
            active.append(toggle(i, True))
        steps(shot("running") + press("project-logs-" + projects[0]["id"]) + wait("project-log-editor")
              + shot("log") + press("project-file-close"))
        assert f"Started {name} 0" in (owner / "project-logs" / (projects[0]["id"] + ".out.log")).read_text()
        note = "Edited label"
        steps(press("project-edit-" + projects[0]["id"]) + field("project-comment", note)
              + press("project-save") + label(note))
        projects[0]["comment"] = note
        assert ready(ports[0]) == active[0]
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
                steps('app.onDialog(()=>"Confirm")\n' + press(button) + wait("terminal-hide")
                      + 'expect(app.dialogs().some(d=>Object.values(d).some(v=>typeof v==="string" && v.includes('
                      + json.dumps(command) + ')))).toBe(true)\n' + press("terminal-hide") + action(button, after))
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
                  + wait("select-" + quote(rows[0]["bin"], safe="")) + press("tab-versions")
                  + uninstall + press(package) + press("version-delete-force") + wait("version-delete-input")
                  + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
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
              + press("project-runtime") + label(first + " · " + str(binary))
              + f'await app.press({json.dumps("text:" + first + " · " + str(binary))})\n'
              + press("project-save") + 'await app.waitUntil(()=>!app.count("id:project-save"))\n')
        assert json.loads(doc.read_text())[0]["binVersion"] == first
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
