"""Drive the registered n8n module in a temporary application, database and npm home."""
import argparse
import json
from pathlib import Path
import runpy
import sqlite3
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture, contains = (helpers[key] for key in ("wait", "press", "capture", "contains"))


def write(path, text, executable=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(0o700 if executable else 0o600)


def profile(home):
    owner = home / "n8n"
    root = owner / "home"
    write(owner / "initialized", "")
    binary = root / "bin/n8n"
    write(binary, """#!/bin/sh
case "$1" in
--version) echo 2.2.1 ;;
start) echo "Editor is now accessible"; exec /bin/sleep 600 ;;
*) exit 93 ;;
esac
""", True)
    write(root / "bin/npm", """#!/bin/sh
set -eu
test "$*" = 'install -g n8n@2.3.0'
echo "$*" > "$HOME/requests"
echo "Installing n8n@2.3.0"
/bin/sleep 2
echo "Completed"
""", True)
    write(root / "catalog.json", json.dumps({"versions": dict.fromkeys(
        ["2.3.0", "2.2.1", "2.2.0", "2.1.0", "2.0.0", "1.2.0-beta"], {})}))
    write(owner / "preferences.json", json.dumps(dict(dirs=[], notes={}, selected=str(binary))))
    template = (Path(__file__).resolve().parents[2] / "crates/modules/n8n/src/n8n.env.default").read_text()
    write(owner / "n8n.env.default", template)
    write(owner / "n8n.env", template.replace("# N8N_PORT=", "N8N_PORT=")
          .replace("# N8N_OWNER_EMAIL=", "N8N_OWNER_EMAIL=owner@example.invalid"))
    write(owner / "n8n-2.2.1-start-out.log", "n8n ready on 127.0.0.1, port 5678\n")
    for folder in (".n8n", "n8n"):
        directory = root / folder
        directory.mkdir()
        with sqlite3.connect(directory / "database.sqlite") as db:
            db.execute("CREATE TABLE user(id TEXT PRIMARY KEY,email TEXT UNIQUE,firstName TEXT,lastName TEXT,"
                       "roleSlug TEXT,disabled INTEGER,password TEXT,createdAt TEXT,updatedAt TEXT)")
            for name, first, disabled in (("owner", "Alex", 0), ("admin", "Casey", 1), ("member", "Morgan", 0)):
                db.execute("INSERT INTO user VALUES (?,?,?,?,?,?,?,NULL,NULL)",
                           (name, name + "@example.invalid", first, "Demo", "global:" + name,
                            disabled, None if name == "member" else "fixture"))
    return binary, root


def run(base, output, language):
    home = base / "app"
    binary, root = profile(home)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli "
                 "sdkman kimi claudeCode codex copilotCli openCode antigravity").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["n8n"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    english = language == "en"
    write(home / "settings.json", json.dumps(dict(locale="en" if english else "zh-CN",
          theme="light" if english else "dark", accent="#409eff",
          editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))

    def shot(state):
        print(language, state, flush=True)
        return capture(output, language + "-" + state)

    def field(key, value):
        return f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(value)}}})\n'

    row = quote(str(binary), safe="")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-n8n")
             + press("tab-service") + wait("service-start-" + row) + shot("service"))
        step(press("tab-versions") + wait("n8n-uninstall-2.2.1") + shot("versions")
             + press("n8n-install-2.3.0") + wait("n8n-task") + shot("install"))
        step(press("tab-config") + press("tab-versions") + wait("n8n-confirm") + shot("installed")
             + press("n8n-confirm") + wait("n8n-install-2.3.0"))
        assert (root / "requests").read_text().strip() == "install -g n8n@2.3.0"
        step(press("tab-config") + wait("n8n-config-editor") + shot("config")
             + press("tab-common") + wait("common-N8N_PORT") + shot("common"))
        cancel = "Cancel" if english else "取消"
        step('await app.scroll("id:n8n-common", 1700)\n' + wait("n8n-reset-owner") + shot("common-bottom")
             + f'app.onDialog(()=>"{cancel}")\n' + press("n8n-reset-owner")
             + 'await app.wait(400)\nexpect(app.dialogs().length > 0).toBe(true)\n'
             + press("tab-code") + press("tab-users") + wait("n8n-users-more-member") + shot("users"))
        step(press("n8n-users-scan") + wait("n8n-users-dialog-scan") + shot("scan") + press("n8n-users-cancel"))
        for key in ("create", "owner"):
            dialog = "ownerPassword" if key == "owner" else key
            step(press("n8n-users-" + key) + wait("n8n-users-dialog-" + dialog)
                 + shot(key)
                 + (press("n8n-users-roleSlug") + shot("role-options") + 'await app.keyboard.press("Escape")\n'
                    if key == "create" else "")
                 + press("n8n-users-cancel"))
        for mode in ("name", "password", "role", "delete"):
            member = "owner" if mode == "name" else "member"
            step(press("n8n-users-more-" + member) + wait("n8n-users-action-" + mode)
                 + (shot("menu-" + member) if mode in ("name", "password") else "")
                 + press("n8n-users-action-" + mode) + wait("n8n-users-dialog-" + mode)
                 + shot(mode)
                 + press("n8n-users-cancel"))
        step(press("n8n-users-more-member") + press("n8n-users-action-name")
             + field("n8n-users-firstName", "Edited") + press("n8n-users-confirm") + 'await app.wait(700)\n')
        with sqlite3.connect(root / ".n8n/database.sqlite") as db:
            assert db.execute("SELECT firstName FROM user WHERE id='member'").fetchone() == ("Edited",)
        step(press("notice-close") + press("tab-logs") + wait("n8n-log") + shot("logs"))
        step(press("tab-service") + press("service-start-" + row) + wait("n8n-dashboard") + shot("running")
             + press("service-stop-" + row) + wait("service-start-" + row))
        with sqlite3.connect(root / ".n8n/database.sqlite") as db:
            db.execute("DELETE FROM user")
        step(press("tab-users") + wait("n8n-users-empty") + shot("users-empty"))
        write(root / "catalog.json", '{"versions":{}}')
        step(press("tab-versions") + press("n8n-refresh-versions") + wait("n8n-versions-empty") + shot("versions-empty"))
        print(language, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--language", choices=["en", "zh"])
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for locale in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-n8n-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale)
