"""Test the PHP site row commands in an isolated macOS AppKit window."""
import argparse
import json
from pathlib import Path
import socket
import subprocess
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, show_site_navigation, wait


def shot(name):
    path = args.screenshots_dir.resolve() / (name + ".png")
    return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(path))})\n'


def type_text(key, value):
    return (wait(key) + f'await app.clear("id:{key}")\nawait app.type("id:{key}",{json.dumps(value)})\n'
            + f'expect(app.value("id:{key}")).toBe({json.dumps(value)})\n')


def park(step, store, project):
    contents = store.read_bytes()
    menu = press("site-menu-101") + press("site-park-101")
    step('app.onDialog(()=>"Cancel")\n' + menu + 'await app.wait(550)\n')
    assert contents == store.read_bytes()
    step('app.onDialog(()=>"Confirm")\n' + menu + wait("site-tree-101") + shot("park"))
    child, parent = json.loads(store.read_text())
    assert child["id"] != parent["id"] and parent["name"] == "shop.test"
    assert child["name"] == "api.shop.test" and child["alias"] == "api.shop.invalid\napi.store.test"
    assert Path(child["root"]) == project / "api" and child["nginx"]["rewrite"] == ""
    assert child["useSSL"] and not child["ssl"]["key"] and not child["ssl"]["cert"]
    assert parent["ssl"]["key"] and parent["ssl"]["cert"]
    key = "site-menu-" + child["id"]
    step(wait(key) + 'await app.waitFor("label:http://api.shop.test:18080")\n'
         + 'await app.waitFor("label:https://shop.test:18443")\n' + press("site-tree-101")
         + f'await app.waitUntil(()=>!app.count("id:{key}"))\n' + shot("folded")
         + type_text("site-search", "api.") + wait(key)
         + 'expect(app.count("id:site-menu-101")).toBe(0)\n'
         + press("site-search-clear") + press("site-tree-101") + wait(key))
    step('app.onDialog(()=>"Confirm")\n' + menu + 'await app.wait(700)\n' + wait(key))
    assert json.loads(store.read_text()) == [child, parent]
    print("PASS cancelled park, manual TLS, aliases, no symlinks, fold, filter and stable child on repeat")


def logs(step, store, home):
    contents = store.read_bytes()
    owner = home / "hosts/vhost/logs"
    owner.mkdir(exist_ok=True, parents=True)
    path = owner / "101.log"
    path.write_text("first request\n")
    other = owner / "101.error.log"
    other.write_text("error log of site 101\n")
    step(press("site-menu-101") + press("site-log-101") + wait("site-log-nginx-access")
         + press("site-log-nginx-access") + wait("site-log-editor")
         + 'await app.waitUntil(()=>app.value("id:site-log-editor").includes("first request"))\n')
    with path.open("a") as file:
        file.write("later request\n")
    step('await app.waitUntil(()=>app.value("id:site-log-editor").includes("later request"))\n' + shot("log"))
    path.rename(owner / "101.log.1")
    path.write_text("rotated\n")
    step('await app.waitUntil(()=>app.value("id:site-log-editor")==="rotated\\n")\n'
         + 'app.onDialog(()=>"Cancel")\n' + press("log-clear")
         + 'await app.waitUntil(()=>app.enabled("id:log-clear"))\n')
    assert path.read_text() == "rotated\n"
    step('app.onDialog(()=>"Confirm")\n' + press("log-clear")
         + 'await app.waitUntil(()=>app.value("id:site-log-editor")==="")\n'
         + press("site-log-nginx-error")
         + 'await app.waitUntil(()=>app.value("id:site-log-editor").includes("error log of site 101"))\n'
         + shot("error-log") + press("site-log-close"))
    assert path.read_bytes() == b"" and other.read_text() == "error log of site 101\n"
    assert (owner / "101.log.1").read_text() == "first request\nlater request\n"
    assert json.loads((home / "hosts/site-log-kind.json").read_text()) == "nginx-error"
    assert store.read_bytes() == contents
    print("PASS selected site file, append, rotation, cancel clear, confirm clear, tab identity and persistence")


def cold(step, store, home):
    # Visiting the Site list must not require a detour through the service tab.
    contents = store.read_bytes()
    step(press("site-menu-101") + 'await app.wait(900)\n' + shot("cold")
         + 'await app.waitFor("id:site-config-caddy-101",{timeout:12000})\n'
         + 'expect(app.count("id:site-config-apache-101")).toBe(0)\n'
         + 'expect(app.count("id:site-config-nginx-101")).toBe(0)\n'
         + 'expect(app.count("id:site-config-frankenphp-101")).toBe(0)\n'
         + shot("cold-ready") + press("site-log-101"))
    step(wait("site-log-editor")
         + 'await app.waitUntil(()=>app.value("id:site-log-editor").includes("historical caddy request"))\n'
         + shot("cold-log") + press("site-log-close"))
    assert not json.loads((home / "caddy/preferences.json").read_text())["selected"]
    assert json.loads((home / "hosts/site-log-kind.json").read_text()) == "caddy"
    assert store.read_bytes() == contents
    print("PASS cold configuration menu and initial site log without selecting or starting Caddy")


def old_format(step, store, home):
    saved = store.read_bytes()
    config = home / "nginx/common/conf/flyenv-sites.conf"
    assert not config.exists()
    more = ["export", "import-backup", "copy-mappings", "show-mappings", "vhost-templates", "create-project"]
    def six_items(label):
        step(press("site-more") + wait("site-create-project") + shot(label)
             + 'const items=' + json.dumps(["id:site-" + key for key in more]) + '\n'
             + 'expect(items.filter(key=>app.count(key)!==1).join(",")).toBe("")\n'
             + 'const positions=items.map(id=>app.layout(id).y)\n'
             + 'expect(positions.every((v,i)=>!i||positions[i-1]<v)).toBe(true)\n'
             + 'expect(app.count("id:site-apply")).toBe(0)\nawait app.keyboard.press("Escape")\n')
    six_items("old-format")
    assert store.read_bytes() == saved and not config.exists()
    legacy, = json.loads(saved)
    native = dict(legacy, id=102, name="new.test", alias="", phpBin=None)
    mixed = json.dumps([legacy, native]).encode()
    store.write_bytes(mixed)
    step(press("site-refresh") + wait("site-menu-102"))
    six_items("mixed")
    assert store.read_bytes() == mixed and not config.exists()
    step(press("site-menu-101") + press("site-edit-101") + press("site-save")
         + 'await app.waitUntil(()=>!app.count("id:site-save")&&app.enabled("id:site-more"))\n'
         + 'expect(app.count("id:site-apply")).toBe(0)\n')
    edited, neighbor = json.loads(store.read_bytes())
    assert "shop.test" in config.read_text() and edited["id"] == 101 and neighbor == native
    print("PASS legacy six-item menu, no config write until edit/save, no redundant retry")


def stopped(step, store, home, ports):
    # Compare to the first line before saving. Hiding only the wording must
    # not leave the old 36-point row or a substitute notification behind.
    step(shot("before") + 'console.log("first row",app.layout("id:site-row-101").y)\n')
    edit = press("site-menu-101") + press("site-edit-101") + wait("site-name")
    idle = ('await app.waitUntil(()=>!app.count("id:site-save")&&app.enabled("id:site-more"))\n'
            'expect(app.count("id:site-apply")).toBe(0)\n'
            'expect(app.texts().some(s=>/Saved\\. (Start Nginx|Stopped web servers)|站点已保存。/.test(s))).toBe(false)\n')
    def check(label, action):
        step('const y=app.layout("id:site-row-101").y\n' + action + idle + shot(label)
             + 'expect(app.layout("id:site-row-101").y).toBe(y)\n'
             + 'console.log("first row after",app.layout("id:site-row-101").y)\n')
        assert not (home / "nginx/common/logs/nginx.pid").exists()
        for port in ports:
            with socket.socket() as probe:
                probe.bind(("127.0.0.1", port))
    check("single", edit + press("site-save"))
    assert "first.test" in (home / "nginx/common/conf/flyenv-sites.conf").read_text()
    fixture = dict(stopped=True, engines=[], locale="zh-CN" if args.zh_dark else "en",
                   saved=json.loads(store.read_text()))
    (args.screenshots_dir / "rows.json").write_text(json.dumps(fixture))
    check("multiple", edit
          + type_text("site-apache-http-port", str(ports[1])) + press("site-save"))
    assert json.loads(store.read_text())[0]["port"]["apache"] == ports[1]
    confirm = "确定" if args.zh_dark else "Confirm"
    check("removed", f'app.onDialog(()=>"{confirm}")\n' + press("site-menu-102") + press("site-remove-102")
          + 'await app.waitUntil(()=>!app.count("id:site-row-102"))\n')
    assert [s["name"] for s in json.loads(store.read_text())] == ["first.test"]
    print("PASS stopped servers, single and multiple engines, edit and delete without notices or a layout shift")


def retry(step, store, home):
    # The private registration commits before the web servers apply it.
    witness = home / "nginx/unrelated"
    retry_visible = ('expect(app.count("id:site-apply")).toBe(1)\n'
                     'expect(app.texts().filter(s=>s.includes("Nginx:")).length).toBe(1)\n')
    step(press("site-menu-101") + press("site-edit-101") + type_text("site-mark", "Committed")
         + press("site-save") + 'await app.waitUntil(()=>!app.count("id:site-save"))\n'
         + wait("site-apply") + shot("failed") + retry_visible)
    saved = store.read_bytes()
    assert json.loads(saved)[0]["mark"] == "Committed" and witness.read_text() == "preserved"
    preview = home / "app.hosts.txt"
    private = preview.read_bytes()
    assert b"shop.test" in private
    step(press("site-refresh") + 'await app.waitUntil(()=>app.enabled("id:site-refresh"))\n'
         + shot("reloaded") + retry_visible)
    step(press("site-more") + wait("site-create-project") + retry_visible
         + 'await app.keyboard.press("Escape")\nawait app.wait(350)\n'
         + press("site-apply") + 'await app.waitUntil(()=>app.enabled("id:site-apply"))\n'
         + retry_visible)
    step(press("site-project") + press("site-project-tomcat") + wait("tc-add")
         + 'await app.waitUntil(()=>app.enabled("id:site-project"))\n'
         + press("site-project") + press("site-project-php") + wait("site-menu-101")
         + 'await app.waitUntil(()=>app.enabled("id:site-refresh"))\n' + retry_visible)
    assert store.read_bytes() == saved and witness.read_text() == "preserved"
    witness.rename(home / "unrelated")
    step(press("site-apply") + 'await app.waitUntil(()=>!app.count("id:site-apply"))\n'
         + 'expect(app.texts().some(s=>s.includes("Saved. Start Nginx"))).toBe(false)\n'
         + 'expect(app.texts().some(s=>s.includes("Nginx:"))).toBe(false)\n' + shot("retried"))
    assert store.read_bytes() == saved and (home / "unrelated").read_text() == "preserved"
    assert preview.read_bytes() == private
    assert "shop.test" in (home / "nginx/common/conf/flyenv-sites.conf").read_text()
    print("PASS engine error separate from registration, same-revision retry after refresh and project switch, Nginx applied")


def finder(step, store, base):
    from nginx_window import host_pid
    helper = base / "verify-selection"
    subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                   check=True, timeout=120)
    pid = host_pid()
    initial = store.read_bytes()
    mappings = base / "app/app.hosts.txt"
    assert mappings.read_bytes() == "\n".join(
        f"{ip}     {name}" for name in ("shop.invalid", "shop.test", "store.test")
        for ip in ("127.0.0.1", "::1")).encode()
    before = mappings.stat()
    for target, menu, action in ((mappings, "site-more", "site-show-mappings"),
                                 (base / "web", "site-menu-101", "site-reveal-101")):
        (target.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press(menu) + press(action))
        subprocess.run([helper, pid, "nsh-app-flyenv-native-macos-host", "verify-site-reveal", target],
                       check=True, timeout=25)
    assert store.read_bytes() == initial and mappings.stat().st_ino == before.st_ino
    assert mappings.stat().st_mtime_ns == before.st_mtime_ns
    print("PASS Finder selected private app.hosts.txt and project root without rewriting either registration or preview", flush=True)
    exchange = base / "app/hosts/vhost/managed/rewrite/101.conf"
    step(press("site-menu-101") + press("site-edit-101") + wait("site-rewrite-reveal"))
    assert not exchange.exists()
    step(press("site-rewrite-reveal"))
    (exchange.parent / ("FlyEnv-Finder-Witness-" + exchange.parent.parent.name)).touch()
    subprocess.run([helper, pid, "nsh-app-flyenv-native-macos-host", "verify-site-reveal", exchange],
                   check=True, timeout=25)
    assert exchange.read_bytes() == b""
    step('app.onDialog(()=>"Confirm")\n' + press("site-cancel")
         + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
    assert store.read_bytes() == initial
    print("PASS explicit Open created the ID-scoped exchange file and selected it in Finder")


def paths(step, store, base):
    from nginx_window import host_pid
    helper = base / "verify-paths"
    subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                   check=True, timeout=120)
    cmd = [helper, host_pid(), "nsh-app-flyenv-native-macos-host"]
    initial = store.read_bytes()
    project = base / "FlyEnv-Positive-Root"
    project.mkdir()
    step(press("site-menu-101") + press("site-edit-101") + wait("site-choose-root"))

    def choose(field, target, old):
        folder = field == "root"
        button = "site-choose-" + field
        cancel = "cancel-folder-panel" if folder else "cancel-open-panel"
        action = "choose-private-folder" if folder else "import-site-tls-file"
        for mode in [cancel, cancel, action]:
            with subprocess.Popen([*cmd, mode, target]) as panel:
                try:
                    step(press(button))
                    assert panel.wait(timeout=25) == 0, (button, mode, panel.returncode)
                finally:
                    if panel.poll() is None:
                        panel.terminate()
            expected = str(target) if mode == action else str(old)
            step(f'await app.waitUntil(()=>app.enabled("id:{button}") && '
                 f'app.value("id:site-{field}")==={json.dumps(expected)})\n')
            assert store.read_bytes() == initial

    choose("root", project, base / "web")
    step(press("site-tls") + 'if(!app.count("id:site-choose-certificate"))await app.press("id:site-auto-tls")\n')
    for field, name in [("certificate", "public.crt"), ("key", "private.key")]:
        file = base / name
        file.write_text("Private file panel fixture")
        choose(field, file, "")
        assert file.read_text() == "Private file panel fixture"
    step(shot("paths") + 'app.onDialog(()=>"Confirm")\n' + press("site-cancel")
         + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
    assert store.read_bytes() == initial
    print("PASS directory and both TLS pickers, two cancels each, exact native selection and discard", flush=True)


def quick(step, store, base):
    # This mode requires an unlocked desktop. Target only the child of this runner.
    from nginx_window import host_pid
    driver = base / "doubleclick"
    subprocess.run(["swiftc", Path(__file__).with_name("nginx-double-click.swift"), "-o", driver], check=True)
    name = "site-quick-name-101"
    mark = "site-quick-mark-101"
    def start():
        step('await app.waitFor("text:Shop note")\nconst cell=app.layout("text:Shop note")\n'
             + f'await app.screenshot({json.dumps(str(base / "cell-"))}+Math.round(cell.x+cell.width/2)+"-"+Math.round(cell.y+cell.height/2)+".png")\n')
        frame, = base.glob("cell-*.png")
        subprocess.run([driver, host_pid(), *frame.stem.split("-")[1:]], check=True)
        frame.unlink()
        step(wait(name) + press(name) + press(mark) + 'await app.wait(350)\n' + wait(name))
    original = store.read_bytes()
    stamp = store.stat().st_mtime_ns
    start()
    step(type_text(name, "other.test") + shot("quick-duplicate") + 'await app.keyboard.press("Enter")\n'
         + 'await app.waitFor("text:shop.test")\nawait app.wait(550)\n')
    assert original == store.read_bytes() and stamp == store.stat().st_mtime_ns
    start()
    step(type_text(name, "storefront.test") + type_text(mark, "New note")
         + type_text("site-search", "s") + 'await app.waitFor("text:storefront.test")\n'
         + 'await app.waitFor("text:New note")\n' + shot("quick"))
    site, other = json.loads(store.read_text())
    assert str(site["id"]) == "101" and site["name"] == "storefront.test" and site["mark"] == "New note"
    assert other == json.loads(original)[1]
    print("PASS double-click, internal focus, duplicate revert and leaving the row saves only its own entry")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=["park", "logs", "quick", "cold", "qr-panel", "finder", "paths", "retry", "old-format", "stopped"])
    parser.add_argument("--zh-dark", action="store_true", help="Run the stopped-server scenario in Chinese and dark mode")
    parser.add_argument("--caddy", type=Path, help="Installed Caddy executable for cold discovery")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if args.zh_dark and args.operation != "stopped":
        parser.error("--zh-dark is only supported with stopped")
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-host-row-", dir="/tmp") as directory:
        base = Path(directory).resolve()
        home = base / "app"
        env = prepare(home, base)
        store = home / "hosts/host.json"
        project = base / "web"
        project.mkdir()
        entry = dict(id=101, type="php", name="shop.test", mark="Shop note", root=str(project),
                     alias="shop.invalid\nstore.test", nginx=dict(rewrite=""), useSSL=False,
                     port=dict(nginx=18080, nginx_ssl=18443, apache=0, apache_ssl=0,
                               caddy=0, caddy_ssl=0, frankenphp=0, frankenphp_ssl=0))
        rows = [entry]
        if args.operation == "stopped":
            with socket.socket() as nginx, socket.socket() as apache:
                for listener in (nginx, apache):
                    listener.bind(("127.0.0.1", 0))
                ports = [s.getsockname()[1] for s in (nginx, apache)]
            entry["port"]["nginx"] = ports[0]
            entry.update(name="first.test", mark="", alias="", phpBin=None)
            rows.append(dict(entry, name="second.test", id=102))
            if args.zh_dark:
                (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="dark", accent="#409eff")))
        elif args.operation == "park":
            (project / "api").mkdir()
            (project / "escape").symlink_to(base)
            (project / "index.php").write_text("private fixture")
            cert, key = base / "parent.crt", base / "parent.key"
            subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                            "-subj", "/CN=shop.test", "-keyout", key, "-out", cert], check=True, stderr=subprocess.PIPE)
            entry.update(useSSL=True, autoSSL=False, ssl=dict(cert=str(cert), key=str(key)))
        elif args.operation == "qr-panel":
            from node_window import application_environment
            env = application_environment(base, base / "fnm", base / "nvm")
            user = base / "user"
            user.mkdir()
            env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user), LANG="en_US.UTF-8")
        elif args.operation == "retry":
            entry.update(phpBin=None)
            (home / "nginx").mkdir()
            (home / "nginx/unrelated").write_text("preserved")
        elif args.operation == "quick":
            rows.append(dict(id="102", type="tomcat", name="other.test", root=str(project)))
        elif args.operation == "cold":
            if not args.caddy:
                parser.error("--caddy is required for cold discovery")
            binary = args.caddy.resolve(strict=True)
            show_site_navigation(home, caddy=True, nginx=False, apache=False, frankenphp=False)
            owner = home / "caddy"
            (owner / "logs").mkdir(parents=True)
            (owner / "initialized").touch()
            (owner / "preferences.json").write_text(json.dumps(dict(selected="", notes={}, dirs=[str(binary.parent)])))
            (owner / "logs/101.log").write_text("historical caddy request\n")
        store.write_text(json.dumps(rows))
        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         background=args.operation not in ("quick", "qr-panel", "finder", "paths"),
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step(nav + wait("site-menu-101"))
            if args.operation == "stopped":
                stopped(step, store, home, ports)
            elif args.operation == "park":
                park(step, store, project)
            elif args.operation == "logs":
                logs(step, store, home)
            elif args.operation == "cold":
                cold(step, store, home)
            elif args.operation == "paths":
                paths(step, store, base)
            elif args.operation == "finder":
                finder(step, store, base)
            elif args.operation == "retry":
                retry(step, store, home)
            elif args.operation == "old-format":
                old_format(step, store, home)
            elif args.operation == "qr-panel":
                from tomcat_qr_panel import verify
                url = "http://shop.test:18080"
                step(f'await app.hover("label:{url}")\n' + wait("url-qr-image") + shot("web-qr")
                     + 'await app.hover("id:site-add")\nawait app.wait(700)\n')
                verify(step, base, url, store, web=True)
            else:
                quick(step, store, base)
            assert not (home / "site-network.json").exists()
