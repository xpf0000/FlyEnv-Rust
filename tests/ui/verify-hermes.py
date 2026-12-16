"""Exercise the normal Hermes AppKit entry with isolated files, PTYs and CLI outputs."""
import argparse
import json
from pathlib import Path
import runpy
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture, contains = (helpers[key] for key in ("wait", "press", "capture", "contains"))


def write(path, text, executable=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(0o700 if executable else 0o600)

def profiles(root):
    base = root / ".hermes"
    write(base / "config.yaml", "model:\n  default: preview-model\n  provider: preview\n")
    write(base / ".env", "PREVIEW_MODE=true\n")
    write(base / "SOUL.md", "# Preview assistant\n\nReview the current project.\n")
    for name in ("gateway", "hermes"):
        write(base / "logs" / (name + ".log"), f"2026-01-01 10:00:00 INFO {name} started\n")
    for category, name in (("utilities", "archive"), ("development", "review"), ("writing", "format")):
        write(base / "skills" / category / name / "SKILL.md",
              f"# {name}\n\nReview project changes.\n\n- Check local changes\n- Summarize findings\n")
    (root / "bin").mkdir()
    write(root / "install", """#!/bin/sh
set -eu
echo "Installing Hermes Agent"
/bin/sleep 2
/bin/cp "$HOME/sample" "$HOME/bin/hermes"
echo "Completed"
""", True)
    write(root / "input", '#!/bin/sh\nexec /bin/sleep 30\n', True)
    write(root / "sample", """#!/bin/sh
set -e
echo "$*" >> "$HOME/requests"
case "$1 $2" in
 '--version ') echo 'Hermes Agent v1.2.3';;
 'gateway status')
   if test -e "$HOME/running"; then echo 'User gateway service is running PID: 321';else echo 'User gateway service is stopped';fi;;
 'gateway start') if test ! -e "$HOME/fail"; then /usr/bin/touch "$HOME/running";fi;;
 'gateway stop') /bin/rm "$HOME/running";;
 '--help ') echo "Hermes Agent"; /bin/sleep 1;;
 'sessions list') /bin/sleep 1
   test -e "$HOME/deleted" || echo 'Review changes   2026-01-01   gateway   session-001'
   echo 'Project overview   2026-01-02   cli   session-002'
   echo 'Test report   2026-01-03   cli   session-003';;
 'sessions delete') test "$3" = session-001; echo "Deleting session"; /bin/sleep 1; /usr/bin/touch "$HOME/deleted";;
 'skills list') /bin/sleep 1.3
   echo '│ archive │ utilities │ builtin │ trusted │'
   echo '│ review │ development │ hub │ community │'
   echo '│ format │ writing │ local │ local │';;
 'skills browse') /bin/sleep 0.6
   echo "│ 1 │ check-$4 │ Run project checks │ $8 │ community │"
   echo "│ 2 │ plan-$4 │ Plan the next step │ $8 │ community │"
   echo "│ 3 │ read-$4 │ Read local notes │ $8 │ community │"
   echo "43 skills loaded page $4/3";;
 'skills search') if test "$3" = check;then echo '│ check-1 │ Run project checks │ official │ community │ official/check-1 │';fi;;
 'skills inspect') echo "Skill: $3"; echo 'Source: official'; echo; echo 'Run project checks';;
 'skills install') echo "Installing $3"; /bin/sleep 1;;
 'skills update'|'skills reset'|'skills uninstall') echo "$*";;
 *) exit 90;;
esac
""", True)


def run(base, output, language, details):
    home = base / "app"
    root = home / "ai-fixture"
    profiles(root)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    visibility["showItem"].update(hermes=True, node=False)
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), FLYENV_AI_CLI_FIXTURE=str(root),
               FLYENV_AI_TEST_MARKER="must-not-be-inherited")
    english = language == "en"
    (home / "settings.json").write_text(json.dumps(dict(locale="en" if english else "zh-CN",
        theme="light" if english else "dark", accent="#409eff",
        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        def shot(state):
            return capture(output, f"{language}-hermes-{state}")

        def field(key, value):
            return f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(value)}}})\n'

        cancel = "Cancel" if english else "取消"
        confirm = "Confirm" if english else "确定"
        esc = 'await app.keyboard.press("Escape")\n'
        settle = "await app.wait(800)\n"
        print(language, "service", flush=True)
        if details:
            write(root / "bin/hermes", "#!/bin/sh\n/bin/sleep 2\nexit 1\n", True)
        step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-hermes")
             + wait("hermes-install") + 'await app.hover("id:hermes-service")\n' + shot("missing"))
        if details:
            step(press("hermes-refresh") + shot("loading") + wait("hermes-install"))
            (root / "bin/hermes").unlink()
        step(press("hermes-install") + wait("hermes-cancel") + shot("install")
             + press("tab-config") + press("tab-service") + wait("hermes-confirm")
             + shot("install-done") + press("hermes-confirm") + wait("hermes-start") + shot("installed"))

        def group(name):
            return press("hermes-group-" + name)

        def align(name):
            return f"""
await app.hover("id:hermes-commands")
{{
 const key="id:hermes-group-{name}"
 const area="id:hermes-commands"
 const dy=()=>app.layout(key).y-app.layout(area).y
 for(let i=0;i<3 && Math.abs(dy())>2;i++) {{
   await app.scroll(area,Math.round(dy()))
   await app.wait(600)
 }}
 await app.hover("id:hermes-version")
}}
"""

        step(group("chatSession") + group("category") + settle + shot("commands")
             + group("basicInfo") + group("chatSession") + group("category") + settle + shot("collapsed"))
        for name, first, second in [
            ("gateway", "category", "configuration"), ("providers", "modelAuth", "skillsPlugins"),
            ("memory", "memoryTools", "mcp"), ("logs", "systemLogs", "backupUpdate"),
            ("dashboard", "dashboardTui", "profileOther"),
        ]:
            step(align(first) + group(second) + group(first) + settle + align(first)
                 + shot("commands-" + name) + f'const box=app.layout("id:hermes-group-{first}"), area=app.layout("id:hermes-commands")\nexpect(box.y+box.height/2>=area.y && box.y+box.height/2<area.y+area.height).toBe(true)\n'
                 + group(first) + group(second) + settle)
        if details:
            step(press("tab-skills") + press("tab-all") + wait("hermes-more-check-1")
                 + press("hermes-more-check-1") + press("hermes-action-inspect")
                 + wait("hermes-inspect-close") + shot("skill-inspect") + press("hermes-inspect-close"))
            return
        step(align("basicInfo") + group("chatSession") + group("basicInfo") + settle
             + press("hermes-command-hermes-chat--q") + wait("hermes-cancel")
             + shot("command-input") + press("hermes-cancel") + wait("hermes-version")
             + press("hermes-command-hermes---help") + wait("hermes-cancel") + shot("command")
             + wait("hermes-confirm") + shot("command-done") + press("hermes-confirm"))
        step(press("hermes-start") + shot("starting") + wait("hermes-stop") + 'await app.wait(4150)\n'
             + shot("running") + press("switch-hermes" if english else "hermes-stop") + wait("hermes-start"))
        (root / "fail").touch()
        step(press("hermes-start") + contains("Gateway start failed" if english else "网关启动失败") + shot("gateway-error") + press("notice-close"))
        print(language, "files", flush=True)
        step(press("tab-config") + wait("hermes-config-editor") + shot("config") + press("tab-.env")
             + shot("env") + press("tab-SOUL.md") + shot("soul") + press("tab-logs")
             + wait("tab-hermes.log") + press("tab-hermes.log") + shot("log")
             + press("tab-gateway.log") + shot("gateway-log"))
        write(root / ".hermes/config.yaml", (root / ".hermes/config.yaml").read_text() + "skills:\n  disabled: [format]\n")
        print(language, "sessions", flush=True)
        step(press("tab-sessions") + shot("sessions-busy") + wait("hermes-delete-session-001") + shot("sessions")
             + field("hermes-session-search", "REVIEW") + shot("sessions-filter")
             + f'app.onDialog(()=>"{cancel}")\n' + press("hermes-delete-session-001")
             + 'expect(app.dialogs().length > 0).toBe(true)\n')
        assert not (root / "deleted").exists()
        step(field("hermes-session-search", "unmatched") + shot("sessions-empty")
             + f'await app.clear("id:hermes-session-search")\napp.onDialog(()=>"{confirm}")\n'
             + press("hermes-delete-session-001") + wait("hermes-cancel") + shot("session-task")
             + wait("hermes-confirm") + shot("session-task-done") + press("hermes-confirm") + wait("hermes-delete-session-002"))
        assert (root / "deleted").exists()
        print(language, "skills", flush=True)
        step(press("tab-skills") + shot("skills-loading") + wait("hermes-more-format") + shot("skills")
             + field("hermes-filter", "WRITING") + shot("skills-filter") + field("hermes-filter", "empty")
             + shot("skills-empty") + 'await app.clear("id:hermes-filter")\n')
        for name, kind in (("archive", "builtin"), ("format", "local"), ("review", "hub")):
            step(press("hermes-more-" + name) + shot(kind + "-menu") + esc)
        for name, action in (("review", "uninstall"), ("archive", "reset")):
            step(f'app.onDialog(()=>"{cancel}")\n' + press("hermes-more-" + name) + press("hermes-action-" + action)
                 + 'expect(app.dialogs().length > 0).toBe(true)\n')
            assert "skills " + action not in (root / "requests").read_text()
        step(press("hermes-more-review") + press("hermes-action-view") + wait("ai-skill-editor")
             + shot("skill-both") + press("ai-skill-code") + shot("skill-code")
             + press("ai-skill-preview") + shot("skill-preview") + press("ai-skill-close"))
        step(press("hermes-more-format") + press("hermes-action-enable") + wait("notice-close") + settle + shot("enabled"))
        assert "format" not in (root / ".hermes/config.yaml").read_text()
        print(language, "catalog", flush=True)
        for source in ("all", "official", "skills-sh", "well-known", "github", "clawhub", "lobehub"):
            step(press("tab-" + source) + wait("hermes-more-check-1") + shot("skills-" + source))
        size = "10/page" if english else "10 条/页"
        step(press("tab-all") + press("hermes-page-2") + wait("hermes-more-check-2") + shot("skills-page")
             + press("hermes-size") + shot("page-sizes") + f'await app.press("text:{size}")\n' + wait("hermes-more-check-1"))
        assert "--size 10" in (root / "requests").read_text()
        step(field("hermes-query", "unmatched")
             + press("hermes-search") + settle + shot("online-empty") + press("hermes-clear")
             + wait("hermes-more-check-1") + field("hermes-query", "check")
             + press("hermes-search") + wait("hermes-more-check-1") + shot("skills-search"))
        step(press("hermes-more-check-1") + shot("online-menu") + press("hermes-action-inspect")
             + wait("hermes-inspect-close") + shot("skill-inspect") + press("hermes-inspect-close")
             + press("hermes-more-check-1") + press("hermes-action-install") + wait("hermes-cancel")
             + shot("skill-install") + wait("hermes-confirm") + shot("skill-install-done") + press("hermes-confirm"))
        assert "skills install check-1" in (root / "requests").read_text()
        assert "chat -q" not in (root / "requests").read_text()
        print(language, "passed", flush=True)
    if english:
        (root / "requests").write_text("")
        (root / "running").touch()
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(press("switch-hermes") + settle + press("nav-hermes") + wait("hermes-stop"))
        requests = (root / "requests").read_text()
        assert "gateway status" in requests and "gateway stop" not in requests and "gateway start" not in requests


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--details-only", action="store_true")
    parser.add_argument("--language", choices=["en", "zh"])
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for locale in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-hermes-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale, args.details_only)
