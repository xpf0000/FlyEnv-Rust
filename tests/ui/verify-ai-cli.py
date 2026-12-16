"""Drive registered AI Coding pages with private profiles, fake commands and a real PTY."""
import argparse
import hashlib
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

clients = {
    "kimi": ("kimi", ".kimi-code/config.toml"),
    "claudeCode": ("claude", ".claude/settings.json"),
    "codex": ("codex", ".codex/config.toml"),
    "openCode": ("opencode", ".config/opencode/opencode.jsonc"),
    "antigravity": ("agy", ".gemini/antigravity-cli/settings.json"),
    "copilotCli": ("copilot", ".copilot/config.json"),
}


def write(file, text, executable=False):
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)
    file.chmod(0o700 if executable else 0o600)


def fill(field, value):
    return f'await app.clear("id:{field}")\nawait app.paste("id:{field}",{{text:{json.dumps(value)}}})\n'


def profiles(root):
    work = root / "project"
    work.mkdir(parents=True)
    for _, relative in clients.values():
        file = root / relative
        write(file, 'model = "preview"\n# keep\n' if file.suffix == ".toml" else '{"model":"preview","keep":1}')
    write(root / "record", '#!/bin/sh\nset -eu\nprintf "%s\\n" "$@" > dispatched\n', True)
    write(root / "install", """#!/bin/sh
set -eu
test -z "${FLYENV_AI_TEST_MARKER:-}" || exit 93
printf '%s\\n' "$2" > "$1.request"
case "$1" in
    codex) echo "fixture pending"; exec /bin/sleep 60 ;;
    kimi) exit 7 ;;
esac
""", True)
    write(root / ".kimi-code/session_index.jsonl", json.dumps(dict(sessionId="sample", workDir=str(work))))
    write(root / ".kimi-code/sessions/bucket/sample/state.json", '{"title":"Build preview"}')
    write(root / ".claude/projects/project/sample.jsonl", json.dumps(dict(
        cwd=str(work), type="user", message={"content": [{"type": "text", "text": "Build preview"}]})))
    write(root / ".codex/sessions/2026/05/sample.jsonl", "\n".join(map(json.dumps, [
        dict(type="session_meta", payload=dict(id="sample", cwd=str(work))),
        dict(type="response_item", payload=dict(type="message", role="user",
             content=[{"type": "input_text", "text": "Build preview"}])),
    ])))
    directory = root / ".gemini/antigravity-cli/conversations"
    directory.mkdir()
    with sqlite3.connect(directory / "sample.db") as db:
        db.executescript("CREATE TABLE trajectory_meta(cascade_id TEXT); INSERT INTO trajectory_meta VALUES('sample');"
                         "CREATE TABLE trajectory_metadata_blob(id TEXT,data BLOB);")
        db.execute("INSERT INTO trajectory_metadata_blob VALUES('main',?)", [(chr(0)+work.as_uri()+chr(0)).encode()])
    with sqlite3.connect(root / ".copilot/session-store.db") as db:
        db.executescript("CREATE TABLE sessions(id TEXT PRIMARY KEY,cwd TEXT,summary TEXT,updated_at TEXT);"
                         "CREATE TABLE turns(session_id TEXT,turn_index INTEGER,user_message TEXT);")
        db.execute("INSERT INTO sessions VALUES('sample',?,'Build preview','2026-08-20T10:00:00Z')", [str(work)])
    write(root / ".kimi-code/logs/main.log", "Kimi ready\n")
    write(root / ".kimi-code/logs/task.log", "Task finished\n")
    write(root / ".local/share/opencode/auth.json", '{"local":{"type":"api"},"preview":{"type":"oauth"}}')
    for client in (".copilot", ".gemini/antigravity-cli"):
        write(root / client / "skills/sample/SKILL.md", "---\nname: sample\ndescription: Build a preview\n---\n# Preview\n\nOpen the project.\n")
    return work


def run(base, output, language, selected, skills_only):
    home = base / "app"
    root = home / "ai-fixture"
    work = profiles(root)
    group = quote(str(work), safe="")
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"].update(dict.fromkeys(clients, True))
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), FLYENV_AI_CLI_FIXTURE=str(root),
               FLYENV_AI_TEST_MARKER="must-not-be-inherited")
    english = language == "en"
    (home / "settings.json").write_text(json.dumps(dict(locale="en" if english else "zh-CN",
        theme="light" if english else "dark", accent="#409eff",
        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        for flag in selected:
            name, relative = clients[flag]
            print(language, flag, flush=True)

            def shot(state):
                return capture(output, f"{language}-{flag}-{state}")

            step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-" + flag)
                 + wait("ai-missing") + 'await app.hover("id:ai-service")\n' + shot("missing"))
            if flag == "codex":
                step(press("ai-install") + wait("ai-task") + shot("install")
                     + press("tab-config") + press("tab-service") + wait("ai-task")
                     + press("ai-cancel") + wait("ai-missing"))
                assert (root / "codex.request").read_text().strip() == "curl -fsSL https://chatgpt.com/codex/install.sh | sh"
            if flag == "kimi":
                step(press("ai-install") + wait("ai-confirm") + contains("7") + shot("failed")
                     + press("ai-confirm") + wait("ai-missing"))
            listing = json.dumps([dict(id="sample", title="Build preview", directory=str(work), updated=1787000000000)])
            skill = root / (".copilot" if flag == "copilotCli" else ".gemini/antigravity-cli") / "skills/sample/SKILL.md"
            skills = json.dumps([dict(name="sample", description="Build a preview", path=str(skill))])
            plugins = json.dumps(dict(installed=[dict(id="preview@local", name="Preview", installed=True, enabled=True)],
                                      available=[dict(id="example@local", pluginId="example@local", name="Example")]))
            write(root / "bin" / name, f"""#!/bin/sh
set -eu
test -z "${{FLYENV_AI_TEST_MARKER:-}}" || exit 93
case "$1" in
--version) echo "1.2.3" ;;
session) echo '{listing}' ;;
export) echo exported ;;
plugin) echo '{plugins}' ;;
skill) echo '{skills}' ;;
stats) printf '│ OVERVIEW │\\n│Sessions  12 │\\n│Messages  92 │\\n│ TOKENS │\\n│Input  500 │\\n' ;;
mcp)
    case "$2" in
    list) if test -e "$HOME/{name}.added"; then echo '[{{"name":"preview","command":"node","args":["example"]}}]'; else echo '[]'; fi ;;
    add) touch "$HOME/{name}.added"; echo added ;;
    *) exit 2 ;;
    esac ;;
*) exit 2 ;;
esac
""", True)
            def check_skills():
                key = hashlib.sha256(bytes(9) + bytes(skill)).hexdigest()
                step(press("tab-skills") + wait("ai-skills-list") + shot("skills")
                     + press("ai-skills-more-" + key) + press("ai-skills-preview") + wait("ai-skill-editor")
                     + wait("ai-skill-markdown") + shot("skill-view") + press("ai-skill-close"))
            if skills_only:
                check_skills()
                print(language, flag, "skills passed", flush=True)
                continue
            step(press("ai-refresh") + wait("ai-version") + contains("1.2.3") + shot("installed")
                 + press("ai-group-sessions") + press("ai-group-configuration") + shot("commands")
                 + press("tab-config") + wait("ai-config-editor") + shot("config"))
            if flag not in ("openCode", "copilotCli"):
                field = "common-" + ("default_permission_mode" if flag == "kimi" else "model")
                step(press("tab-common") + wait(field) + shot("common"))
                if flag == "codex":
                    step(fill(field, "changed") + press("tab-code") + "await app.wait(900)\n"
                         + press("config-save") + "await app.wait(600)\n")
                    result = (root / relative).read_text()
                    assert "changed" in result and "# keep" in result
                else:
                    step(press("tab-code"))
            if flag == "kimi":
                step(press("tab-logs") + wait("kimi-log-editor") + shot("logs"))
            step(press("tab-sessions") + wait("ai-session-dir-" + group)
                 + press("ai-session-toggle-" + group) + wait("ai-session-row-sample") + shot("sessions"))
            if flag == "codex":
                step(press("ai-session-last-" + group) + "await app.wait(400)\n")
                assert (root / "dispatched").read_text().splitlines() == [str(work), str(root / "bin/codex"), "resume", "--last"]
                if english:
                    step('app.onDialog(()=>"Confirm")\n' + press("ai-session-check-sample")
                         + press("ai-session-delete-selected") + wait("ai-session-empty"))
                    assert not (root / ".codex/sessions/2026/05/sample.jsonl").exists()
            step(press("tab-mcp") + wait("ai-mcp-empty") + shot("mcp-empty")
                 + press("ai-mcp-add") + wait("ai-mcp-dialog") + shot("mcp-add")
                 + (press("tab-mcp-http") if flag == "claudeCode" else
                    press("tab-mcp-remote") if flag == "openCode" else "")
                 + fill("ai-mcp-name", "preview")
                 + fill("ai-mcp-command", "https://example.invalid" if flag in ("kimi", "openCode", "claudeCode") else "node example")
                 + press("ai-mcp-confirm") + wait("ai-mcp-delete-preview") + press("notice-close") + shot("mcp-list"))
            if flag in ("claudeCode", "codex"):
                step(press("tab-plugins") + wait("ai-plugin-list") + shot("plugins")
                     + press("tab-available") + wait("ai-plugin-install-example%40local") + shot("available")
                     + press("ai-plugin-install-example%40local") + wait("ai-confirm") + press("ai-confirm")
                     + wait("ai-plugin-list"))
            if flag == "openCode":
                step(press("tab-stats") + wait("ai-stats-list") + shot("stats")
                     + press("tab-providers") + wait("ai-providers-list") + shot("providers"))
            if flag in ("copilotCli", "antigravity"):
                check_skills()
            print(language, flag, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--language", choices=["en", "zh"])
    parser.add_argument("--client", action="append", choices=list(clients))
    parser.add_argument("--skills-only", action="store_true")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for locale in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-ai-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale, ("antigravity", "copilotCli") if args.skills_only else args.client or clients, args.skills_only)
